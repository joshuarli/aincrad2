use a2_server::bridge::{BridgeOperation, MAX_BRIDGE_REQUESTS};
use a2_server::{PublicationPayload, RealmWriter, ReceiptState, Store, MAX_EVENT_PAGE};
use serde::Serialize;
use serde_json::json;
use std::fs;
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

#[path = "../../server/src/bridge_socket.rs"]
mod bridge_socket;

const O1_READS: usize = 208;
const O1_ACTORS: usize = 16;
const O1_ADVANCES: usize = 10;
const O1_EVENT_READS: usize = O1_ACTORS * 2;

#[derive(Clone, Debug, Serialize)]
struct O1Receipt {
    request_id: String,
    actor: u32,
    state: ReceiptState,
    normalized_order: Option<u32>,
    position: Option<String>,
    lifecycle_completed: bool,
}

#[derive(Clone, Debug, Serialize)]
struct O1WriterReport {
    digest: String,
    final_minute: u32,
    reads: usize,
    event_pages: usize,
    connections_opened: usize,
    applied_commands: usize,
    completed_actions: usize,
    receipts: Vec<O1Receipt>,
    writer_cpu_ticks: u64,
    writer_max_rss_kib: u64,
    bridge_peak_pending: usize,
    bridge_peak_active: usize,
    bridge_peak_reply_dispatch: usize,
    bridge_request_capacity: usize,
    bridge_active_capacity: usize,
    bridge_reply_queue_capacity: usize,
    bridge_reply_producer_reservations: usize,
    bridge_reply_consumer_handoffs: usize,
    bridge_reply_dispatch_capacity: usize,
}

#[cfg(target_os = "linux")]
fn main() {
    if let Err(error) = run() {
        eprintln!("a2-gateway-o1-writer: {error}");
        std::process::exit(1);
    }
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("a2-gateway-o1-writer requires Linux process metrics");
    std::process::exit(1);
}

fn run() -> Result<(), String> {
    let database_url = std::env::var("A2_O1_DATABASE").map_err(|error| error.to_string())?;
    let server_binary = PathBuf::from(std::env::var_os("A2_SERVER_TEST_SERVER_BINARY").ok_or("set A2_SERVER_TEST_SERVER_BINARY")?);
    let realm = std::env::var("A2_O1_REALM").map_err(|error| error.to_string())?;
    let cutoff = std::env::var("A2_O1_CUTOFF_MINUTE")
        .map_err(|error| error.to_string())?
        .parse::<u32>()
        .map_err(|error| error.to_string())?;
    let start = cutoff.checked_sub(5).ok_or("O1 cutoff must allow a five-minute lead-in")?;
    let socket_path = PathBuf::from(std::env::var_os("A2_O1_SOCKET").ok_or("set A2_O1_SOCKET")?);
    let mut writer = RealmWriter::take_over(
        Store::connect_nominated_build(&database_url, &server_binary)?,
        &realm,
    )?;
    assert_eq!(writer.now()?, o1_instant(start));
    let mut bridge = bridge_socket::BridgeSocket::bind(&socket_path, &realm)?;
    println!("O1_READY");
    std::io::stdout().flush().map_err(|error| error.to_string())?;
    let stdin = std::io::stdin();
    let mut input = stdin.lock();
    let mut begin = String::new();
    if input.read_line(&mut begin).map_err(|error| error.to_string())? == 0 || begin.trim() != "begin" {
        return Err("measurement controller did not start the polling interval".into());
    }
    let writer_cpu_start = current_process_cpu_ticks();
    println!("O1_MEASURING");
    std::io::stdout().flush().map_err(|error| error.to_string())?;
    let thresholds = (1..=O1_ADVANCES)
        .map(|step| (O1_READS * step).div_ceil(O1_ADVANCES))
        .collect::<Vec<_>>();
    let mut next_threshold = 0;
    let mut observation_reads = 0;
    let mut event_reads = 0;
    while observation_reads < O1_READS || event_reads < O1_EVENT_READS {
        let mut dispatched = false;
        for _ in 0..8 {
            let Some(incoming) = bridge.try_receive()? else { break };
            let request = incoming.request.map_err(|error| error.message)?;
            let observation_read = matches!(&request.operation, BridgeOperation::Observe { .. });
            let event_read = matches!(&request.operation, BridgeOperation::Events { .. });
            if !observation_read && !event_read {
                return Err("measurement received an unexpected bridge operation".into());
            }
            let response = writer.execute_bridge(request);
            bridge.respond(incoming.id, incoming.stream, response)?;
            if observation_read {
                observation_reads += 1;
                while next_threshold < thresholds.len() && observation_reads >= thresholds[next_threshold] {
                    writer.advance(o1_instant(start + next_threshold as u32 + 1))?;
                    acknowledge_o1_publications(&mut writer)?;
                    next_threshold += 1;
                }
            } else {
                event_reads += 1;
            }
            dispatched = true;
        }
        if !dispatched {
            thread::sleep(Duration::from_millis(1));
        }
    }
    assert_eq!(observation_reads, O1_READS);
    assert_eq!(event_reads, O1_EVENT_READS);
    assert_eq!(next_threshold, O1_ADVANCES);
    assert_eq!(writer.now()?, o1_instant(start + O1_ADVANCES as u32));
    let mut finish = String::new();
    assert_ne!(input.read_line(&mut finish).map_err(|error| error.to_string())?, 0);
    assert_eq!(finish.trim(), "finish");
    while {
        let metrics = bridge.queue_metrics();
        metrics.pending != 0 || metrics.active != 0 || metrics.reply_dispatch_pending != 0
    } {
        thread::sleep(Duration::from_millis(1));
    }
    let queue_metrics = bridge.queue_metrics();
    let writer_cpu_ticks = current_process_cpu_ticks().saturating_sub(writer_cpu_start);
    let writer_max_rss_kib = process_max_rss_kib(std::process::id())?;
    println!("O1_POLLING_DONE");
    std::io::stdout().flush().map_err(|error| error.to_string())?;
    let mut store = Store::connect_nominated_build(&database_url, &server_binary)?;
    let receipts = (0..O1_ACTORS)
        .map(|actor_index| -> Result<_, String> {
            let receipt = store.receipt(&realm, &o1_profile(actor_index), &o1_request_id(actor_index))?;
            let completed_order = receipt.normalized_order.ok_or("applied action has no normalized order")?;
            let lifecycle_completed = o1_events_since(&mut store, &realm, &o1_profile(actor_index))?
                .iter()
                .any(|event| {
                    matches!(
                        &event.payload,
                        PublicationPayload::Lifecycle(lifecycle)
                            if lifecycle.normalized_order == completed_order
                                && matches!(
                                    &lifecycle.outcome,
                                    a2_protocol::LifecycleOutcome::Completed { evidence, .. }
                                        if evidence.minutes == 1
                                            && matches!(&evidence.action, a2_protocol::Action::Wait { minutes: 1 })
                                )
                    )
                });
            Ok(O1Receipt {
                request_id: receipt.request_id,
                actor: store.profile(&realm, &o1_profile(actor_index))?
                    .ok_or("measurement profile disappeared")?.actor.0,
                state: receipt.state,
                normalized_order: receipt.normalized_order,
                position: receipt.position,
                lifecycle_completed,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    let applied_commands = receipts.iter().filter(|receipt| receipt.state == ReceiptState::Applied).count();
    let completed_actions = receipts.iter().filter(|receipt| receipt.lifecycle_completed).count();
    let digest = a2_release::Digest::from(writer.digest()?).hex();
    let final_minute = writer.now()?.minute.0;
    bridge.close()?;
    let report = O1WriterReport {
        digest,
        final_minute,
        reads: observation_reads,
        event_pages: event_reads,
        connections_opened: observation_reads + event_reads,
        applied_commands,
        completed_actions,
        receipts,
        writer_cpu_ticks,
        writer_max_rss_kib,
        bridge_peak_pending: queue_metrics.pending_peak,
        bridge_peak_active: queue_metrics.active_peak,
        bridge_peak_reply_dispatch: queue_metrics.reply_dispatch_peak,
        bridge_request_capacity: MAX_BRIDGE_REQUESTS,
        bridge_active_capacity: queue_metrics.active_capacity,
        bridge_reply_queue_capacity: queue_metrics.reply_queue_capacity,
        bridge_reply_producer_reservations: queue_metrics.reply_producer_reservations,
        bridge_reply_consumer_handoffs: queue_metrics.reply_consumer_handoffs,
        bridge_reply_dispatch_capacity: queue_metrics.reply_dispatch_capacity,
    };
    println!("O1_RESULT {}", serde_json::to_string(&report).map_err(|error| error.to_string())?);
    Ok(())
}

fn acknowledge_o1_publications(writer: &mut RealmWriter) -> Result<(), String> {
    loop {
        let publications = writer.publications()?;
        if publications.is_empty() {
            return Ok(());
        }
        for publication in publications {
            writer.acknowledge_publication(&publication)?;
        }
    }
}

fn o1_events_since(
    store: &mut Store,
    realm: &str,
    profile: &str,
) -> Result<Vec<a2_server::Event>, String> {
    let mut events = Vec::new();
    let mut cursor = (0_i64, -1_i32);
    loop {
        let page = store.events_since(realm, profile, cursor.0, cursor.1, MAX_EVENT_PAGE)?;
        if page.is_empty() {
            return Ok(events);
        }
        let complete_page = page.len() == MAX_EVENT_PAGE as usize;
        let last_event = page.last().ok_or("nonempty event page has no last event")?;
        let suffix = last_event.id.strip_prefix(&format!("{realm}:"))
            .ok_or("profile event belongs to another realm")?;
        let (position, ordinal) = suffix.split_once(':').ok_or("event cursor has no ordinal")?;
        cursor = (
            position.parse().map_err(|error: std::num::ParseIntError| error.to_string())?,
            ordinal.parse().map_err(|error: std::num::ParseIntError| error.to_string())?,
        );
        events.extend(page);
        if !complete_page {
            return Ok(events);
        }
    }
}

fn o1_profile(index: usize) -> String {
    format!("poller-{index:02}")
}

fn o1_request_id(index: usize) -> String {
    format!("o1-wait-{index:02}")
}

fn o1_instant(minute: u32) -> a2_runtime::SimInstant {
    serde_json::from_value(json!({ "minute": minute, "subminute_millis": 0 })).unwrap()
}

fn current_process_cpu_ticks() -> u64 {
    process_stat_ticks(Path::new("/proc/self/stat"))
}

fn process_stat_ticks(path: &Path) -> u64 {
    let stat = fs::read_to_string(path).unwrap();
    let close = stat.rfind(')').unwrap();
    let fields = stat[close + 2..].split_whitespace().collect::<Vec<_>>();
    fields[11].parse::<u64>().unwrap() + fields[12].parse::<u64>().unwrap()
}

fn process_max_rss_kib(pid: u32) -> Result<u64, String> {
    let status = fs::read_to_string(format!("/proc/{pid}/status")).map_err(|error| error.to_string())?;
    let value = status.lines()
        .find_map(|line| line.strip_prefix("VmHWM:")
            .and_then(|value| value.split_whitespace().next())
            .and_then(|value| value.parse::<u64>().ok()))
        .ok_or("Linux process status reports no VmHWM")?;
    Ok(value)
}
