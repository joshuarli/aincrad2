use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use a2_base::ids::PlayerId;
use a2_protocol::{Action, LifecycleEvent, LifecycleOutcome, Turn};
use a2_runtime::AuthorityGeneration;
use a2_server::{
    Command, Event, Intent, PublicationPayload, ReceiptState, RealmWriter, Store, MAX_EVENT_PAGE,
};

fn fixture() -> (String, String, PathBuf) {
    let database_url = std::env::var("A2_SERVER_TEST_DATABASE")
        .expect("set A2_SERVER_TEST_DATABASE to a disposable local PostgreSQL database");
    let release = PathBuf::from(
        std::env::var("A2_SERVER_TEST_RELEASE").expect("set A2_SERVER_TEST_RELEASE to a compiled release directory"),
    );
    let server_binary = PathBuf::from(env!("CARGO_BIN_EXE_a2-server"));
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock is after the Unix epoch")
        .as_nanos();
    let realm = format!("lifecycle-recovery-{}-{nonce}", std::process::id());
    let mut store = Store::connect_nominated_build(&database_url, &server_binary).unwrap();
    store.migrate().unwrap();
    store.initialize(&realm, &release, 17).unwrap();
    (database_url, realm, server_binary)
}

fn store(database_url: &str, server_binary: &Path) -> Store {
    Store::connect_nominated_build(database_url, server_binary).unwrap()
}

fn event_cursor(event: &Event, realm: &str) -> (i64, i32) {
    let mut parts = event.id.rsplitn(3, ':');
    let ordinal = parts.next().unwrap().parse().unwrap();
    let position = parts.next().unwrap().parse().unwrap();
    assert_eq!(parts.next(), Some(realm));
    (position, ordinal)
}

fn lifecycle_events(events: &[Event]) -> Vec<(&Event, &LifecycleEvent)> {
    events
        .iter()
        .filter_map(|event| match &event.payload {
            PublicationPayload::Lifecycle(lifecycle) => Some((event, lifecycle)),
            _ => None,
        })
        .collect()
}

#[test]
#[ignore = "requires explicit local PostgreSQL and compiled release"]
fn completed_lifecycle_replays_after_writer_restart() {
    let (database_url, realm, server_binary) = fixture();
    let actor = PlayerId(0);
    let mut writer = RealmWriter::take_over(store(&database_url, &server_binary), &realm).unwrap();
    let generation = writer.claim_profile("alice", actor).unwrap();
    let opportunity = writer
        .opportunities("alice", actor, generation)
        .unwrap()
        .into_iter()
        .find(|opportunity| opportunity.encounter.is_none())
        .expect("Alice has a non-combat opportunity");
    let request_id = "lifecycle-restart-wait";
    let command = Command {
        actor,
        generation,
        not_before: opportunity.cutoff,
        expires: None,
        intent: Intent::Act {
            opportunity: opportunity.id,
            turn: Turn {
                acts: Vec::new(),
                action: Action::Wait { minutes: 1 },
            },
        },
    };
    let payload = a2_release::canonical_json(&command).unwrap();
    let mut ingress = store(&database_url, &server_binary);
    assert_eq!(
        ingress.submit(&realm, "alice", request_id, &payload).unwrap().state,
        ReceiptState::Received
    );

    writer.advance(opportunity.cutoff).unwrap();
    let started_receipt = ingress.receipt(&realm, "alice", request_id).unwrap();
    assert_eq!(started_receipt.state, ReceiptState::Applied);
    let normalized_order = started_receipt
        .normalized_order
        .expect("applied receipt retains its causal order");
    let started_report = started_receipt.result.clone().expect("applied receipt retains its turn report");
    assert!(started_report.act_failures.is_empty());
    assert_eq!(started_report.action_failure, None);

    let initial_events = ingress
        .events_since(&realm, "alice", 0, -1, MAX_EVENT_PAGE)
        .unwrap();
    let started_event = lifecycle_events(&initial_events)
        .into_iter()
        .find(|(_, event)| {
            event.normalized_order == normalized_order
                && event.actor == actor
                && event.generation == generation
                && event.opportunity == opportunity.id
                && matches!(event.outcome, LifecycleOutcome::Started { .. })
        })
        .expect("the applied wait publishes its started lifecycle event");
    let started_event_id = started_event.0.id.clone();
    let started_cursor = event_cursor(started_event.0, &realm);
    let (episode, participants, event_report) = match &started_event.1.outcome {
        LifecycleOutcome::Started {
            episode,
            participants,
            report,
        } => (*episode, participants.clone(), report.clone()),
        _ => unreachable!(),
    };
    assert_eq!(participants, vec![actor]);
    assert_eq!(event_report, started_report);
    let episode_end = started_event
        .1
        .at
        .checked_add_millis(60_000u32)
        .expect("one-minute wait end fits the simulation clock");
    assert_eq!(started_event.1.at, opportunity.cutoff);
    assert!(!lifecycle_events(&initial_events).iter().any(|(_, event)| {
        event.normalized_order == normalized_order
            && matches!(event.outcome, LifecycleOutcome::Completed { .. })
    }));

    writer.checkpoint().unwrap();
    let started_digest = writer.digest().unwrap();
    let started_position = writer.position();
    drop(writer);

    let mut writer = RealmWriter::take_over(store(&database_url, &server_binary), &realm).unwrap();
    assert_eq!(writer.now().unwrap(), opportunity.cutoff);
    assert_eq!(writer.digest().unwrap(), started_digest);
    assert_eq!(writer.position(), started_position);
    writer.advance(episode_end).unwrap();
    let completed_receipt = ingress.receipt(&realm, "alice", request_id).unwrap();
    assert_eq!(completed_receipt.state, ReceiptState::Applied);
    assert_eq!(completed_receipt.normalized_order, Some(normalized_order));

    let completed_events = ingress
        .events_since(&realm, "alice", 0, -1, MAX_EVENT_PAGE)
        .unwrap();
    let completion_entries: Vec<_> = lifecycle_events(&completed_events)
        .into_iter()
        .filter(|(_, event)| {
            event.normalized_order == normalized_order
                && matches!(event.outcome, LifecycleOutcome::Completed { .. })
        })
        .collect();
    assert_eq!(completion_entries.len(), 1);
    let completed_event_id = completion_entries[0].0.id.clone();
    let completed_lifecycle_snapshot = completion_entries[0].1.clone();
    assert!(completed_events.iter().any(|event| event.id == started_event_id));

    let completed_digest = writer.digest().unwrap();
    let completed_position = writer.position();
    drop(writer);

    let recovered = RealmWriter::take_over(store(&database_url, &server_binary), &realm).unwrap();
    assert_eq!(recovered.now().unwrap(), episode_end);
    assert_eq!(recovered.digest().unwrap(), completed_digest);
    assert_eq!(recovered.position(), completed_position);
    let recovered_receipt = ingress.receipt(&realm, "alice", request_id).unwrap();
    assert_eq!(recovered_receipt.state, ReceiptState::Applied);
    assert_eq!(recovered_receipt.normalized_order, Some(normalized_order));
    assert_eq!(recovered_receipt.result, Some(started_report.clone()));

    let recovered_events = ingress
        .events_since(&realm, "alice", 0, -1, MAX_EVENT_PAGE)
        .unwrap();
    let recovered_lifecycles = lifecycle_events(&recovered_events);
    assert_eq!(
        recovered_lifecycles
            .iter()
            .filter(|(_, event)| {
                event.normalized_order == normalized_order
                    && matches!(event.outcome, LifecycleOutcome::Started { .. })
            })
            .count(),
        1
    );
    assert_eq!(
        recovered_lifecycles
            .iter()
            .filter(|(_, event)| {
                event.normalized_order == normalized_order
                    && matches!(event.outcome, LifecycleOutcome::Completed { .. })
            })
            .count(),
        1
    );
    let (completed_event, completed_lifecycle) = recovered_lifecycles
        .into_iter()
        .find(|(_, event)| {
            event.normalized_order == normalized_order
                && matches!(event.outcome, LifecycleOutcome::Completed { .. })
        })
        .expect("the exact episode end publishes completion");
    assert_eq!(completed_event.id, completed_event_id);
    assert_eq!(completed_lifecycle, &completed_lifecycle_snapshot);
    assert!(recovered_events.iter().any(|event| event.id == started_event_id));
    assert_eq!(completed_lifecycle.actor, actor);
    assert_eq!(completed_lifecycle.generation, generation);
    assert_eq!(completed_lifecycle.opportunity, opportunity.id);
    assert_eq!(completed_lifecycle.at, episode_end);
    let (completed_episode, completed_participants, completed_report, evidence) =
        match &completed_lifecycle.outcome {
            LifecycleOutcome::Completed {
                episode,
                participants,
                report,
                evidence,
            } => (*episode, participants.clone(), report.clone(), evidence),
            _ => unreachable!(),
        };
    assert_eq!(completed_episode, episode);
    assert_eq!(completed_participants, participants);
    assert_eq!(completed_report, event_report);
    assert_eq!(evidence.action, Action::Wait { minutes: 1 });
    assert_eq!(evidence.minutes, 1);

    let resumed_page = ingress
        .events_since(&realm, "alice", started_cursor.0, started_cursor.1, MAX_EVENT_PAGE)
        .unwrap();
    let repeated_page = ingress
        .events_since(&realm, "alice", started_cursor.0, started_cursor.1, MAX_EVENT_PAGE)
        .unwrap();
    let resumed_ids: Vec<_> = resumed_page.iter().map(|event| event.id.as_str()).collect();
    let repeated_ids: Vec<_> = repeated_page.iter().map(|event| event.id.as_str()).collect();
    assert_eq!(resumed_ids, repeated_ids);
    assert!(resumed_page.iter().any(|event| event.id == completed_event_id));
    let after_page = resumed_page
        .last()
        .map(|event| event_cursor(event, &realm))
        .unwrap_or(started_cursor);
    assert!(ingress
        .events_since(&realm, "alice", after_page.0, after_page.1, MAX_EVENT_PAGE)
        .unwrap()
        .is_empty());
}
