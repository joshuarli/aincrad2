use serde::Serialize;
#[cfg(target_os = "linux")]
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum SamplePosition {
    Before,
    During,
    After,
}

#[derive(Clone, Debug, Serialize)]
pub struct HostInfo {
    pub os: String,
    pub arch: String,
    pub effective_cpu_count: Option<usize>,
    pub effective_cpu_set: Option<String>,
    pub cpu_topology: MetricState,
    pub cpu_frequency: MetricState,
    pub thermal_state: MetricState,
    pub cgroup_accounting: MetricState,
    pub process_tree_accounting: MetricState,
    pub host_cpu_utilization: MetricState,
    pub host_memory_availability: MetricState,
    pub swap_accounting: MetricState,
    pub pressure_accounting: MetricState,
}

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "state", rename_all = "kebab-case")]
pub enum MetricState {
    Available { detail: String },
    Unsupported { reason: String },
}

#[derive(Clone, Debug, Serialize)]
pub struct HostFrame {
    pub position: SamplePosition,
    pub elapsed_millis: u64,
    pub host_load: Option<[f64; 3]>,
    pub host_cpu_busy_percent: Option<f64>,
    pub available_memory_bytes: Option<u64>,
    pub swap_used_bytes: Option<u64>,
    pub host_memory_pressure: Option<String>,
    pub cpu_pressure_some_micros: Option<u64>,
    pub memory_pressure_some_micros: Option<u64>,
    pub io_pressure_some_micros: Option<u64>,
    pub host_process_count: Option<usize>,
    pub workload_process_count: Option<usize>,
    pub workload_tree_ps_cpu_percent: Option<f64>,
    pub workload_tree_sampled_rss_bytes: Option<u64>,
    pub workload_rss_scope: String,
    pub observer_duration_micros: u64,
    pub errors: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct HostEvidence {
    pub info: HostInfo,
    pub frames: Vec<HostFrame>,
}

pub struct HostObserver {
    started: Instant,
    last_sample: Instant,
    #[cfg(target_os = "linux")]
    previous_cpu: Option<(u64, u64)>,
    evidence: HostEvidence,
}

impl HostObserver {
    pub fn new() -> Self {
        let started = Instant::now();
        let info = host_info();
        Self {
            started,
            last_sample: started,
            #[cfg(target_os = "linux")]
            previous_cpu: None,
            evidence: HostEvidence { info, frames: Vec::new() },
        }
    }

    pub fn sample(&mut self, position: SamplePosition, workload_pid: Option<u32>) {
        let started = Instant::now();
        let mut frame = HostFrame {
            position,
            elapsed_millis: self.started.elapsed().as_millis().min(u128::from(u64::MAX)) as u64,
            host_load: load_average(),
            host_cpu_busy_percent: None,
            available_memory_bytes: None,
            swap_used_bytes: None,
            host_memory_pressure: None,
            cpu_pressure_some_micros: None,
            memory_pressure_some_micros: None,
            io_pressure_some_micros: None,
            host_process_count: None,
            workload_process_count: None,
            workload_tree_ps_cpu_percent: None,
            workload_tree_sampled_rss_bytes: None,
            workload_rss_scope: "unmeasured".into(),
            observer_duration_micros: 0,
            errors: Vec::new(),
        };
        #[cfg(target_os = "linux")]
        {
            linux_memory(&mut frame);
            linux_pressure(&mut frame);
            match linux_cpu_counters() {
                Ok(current) => {
                    if let Some(previous) = self.previous_cpu.replace(current) {
                        frame.host_cpu_busy_percent = cpu_busy_percent(previous, current);
                    }
                }
                Err(error) => frame.errors.push(error),
            }
        }
        #[cfg(target_os = "macos")]
        {
            frame.host_memory_pressure = mac_memory_pressure();
            if frame.host_memory_pressure.is_none() {
                frame.errors.push("memory_pressure -Q did not return a free-memory percentage".into());
            }
        }
        match process_table() {
            Ok(rows) => {
                frame.host_process_count = Some(rows.len());
                if let Some(tree) = workload_pid.and_then(|pid| workload_descendants(&rows, pid)) {
                    frame.workload_process_count = Some(tree.len());
                    frame.workload_tree_ps_cpu_percent = Some(tree.iter().map(|row| row.cpu_percent).sum());
                    frame.workload_tree_sampled_rss_bytes = Some(tree.iter().map(|row| row.rss_bytes).sum());
                    frame.workload_rss_scope = "sum of sampled descendant RSS; shared pages may be counted more than once".into();
                } else {
                    frame.workload_rss_scope = "unavailable because the workload root was not live at sample time".into();
                }
            }
            Err(error) => frame.errors.push(error),
        }
        frame.observer_duration_micros = started.elapsed().as_micros().min(u128::from(u64::MAX)) as u64;
        self.last_sample = Instant::now();
        self.evidence.frames.push(frame);
    }

    pub fn due(&self) -> bool {
        self.last_sample.elapsed() >= Duration::from_secs(1)
    }

    pub fn finish(self) -> HostEvidence {
        self.evidence
    }
}

fn host_info() -> HostInfo {
    let effective_cpu_count = std::thread::available_parallelism().ok().map(usize::from);
    #[cfg(target_os = "linux")]
    let effective_cpu_set = std::fs::read_to_string("/proc/self/status").ok().and_then(|status| status.lines().find_map(|line| line.strip_prefix("Cpus_allowed_list:").map(str::trim).map(str::to_owned)));
    #[cfg(not(target_os = "linux"))]
    let effective_cpu_set = None;
    let cpu_topology = MetricState::Unsupported { reason: "physical-core and SMT topology are not queried".into() };
    let cpu_frequency = MetricState::Unsupported { reason: "frequency counters are not sampled by the gate observer".into() };
    let thermal_state = MetricState::Unsupported { reason: "thermal counters are not sampled by the gate observer".into() };
    let cgroup_accounting = MetricState::Unsupported { reason: "the workload is not placed in an isolated cgroup".into() };
    let process_tree_accounting = match std::env::consts::OS {
        "linux" | "macos" => MetricState::Available { detail: "descendant RSS is sampled with ps; process CPU is ps since-start percent, not an interval delta".into() },
        _ => MetricState::Unsupported { reason: "only macOS and Linux process trees are supported".into() },
    };
    #[cfg(target_os = "linux")]
    let (host_cpu_utilization, host_memory_availability, swap_accounting, pressure_accounting) = (
        MetricState::Available { detail: "aggregate /proc counters sampled during each command".into() },
        MetricState::Available { detail: "MemAvailable in bytes from /proc/meminfo".into() },
        MetricState::Available { detail: "used swap bytes from /proc/meminfo".into() },
        MetricState::Available { detail: "PSI cpu, memory, and io some totals when mounted".into() },
    );
    #[cfg(target_os = "macos")]
    let (host_cpu_utilization, host_memory_availability, swap_accounting, pressure_accounting) = (
        MetricState::Unsupported { reason: "host CPU utilization is not sampled on macOS".into() },
        MetricState::Unsupported { reason: "host available memory is not sampled on macOS".into() },
        MetricState::Unsupported { reason: "host swap counters are not sampled on macOS".into() },
        MetricState::Available { detail: "memory_pressure -Q system-wide free percentage is sampled during commands; runqueue and I/O pressure are unsupported".into() },
    );
    HostInfo {
        os: std::env::consts::OS.into(),
        arch: std::env::consts::ARCH.into(),
        effective_cpu_count,
        effective_cpu_set,
        cpu_topology,
        cpu_frequency,
        thermal_state,
        cgroup_accounting,
        process_tree_accounting,
        host_cpu_utilization,
        host_memory_availability,
        swap_accounting,
        pressure_accounting,
    }
}

#[derive(Clone, Copy)]
struct ProcessRow {
    pid: u32,
    parent: u32,
    cpu_percent: f64,
    rss_bytes: u64,
}

fn process_table() -> Result<Vec<ProcessRow>, String> {
    let mut command = Command::new("ps");
    command.args(["-axo", "pid=,ppid=,%cpu=,rss="]).stdin(Stdio::null()).stderr(Stdio::piped()).stdout(Stdio::piped());
    let output = command.output().map_err(|error| format!("ps could not start: {error}"))?;
    if !output.status.success() {
        return Err(format!("ps failed: {}", String::from_utf8_lossy(&output.stderr).trim()));
    }
    let text = std::str::from_utf8(&output.stdout).map_err(|_| "ps returned non-UTF-8 process data")?;
    let mut rows = Vec::new();
    for line in text.lines() {
        let fields = line.split_whitespace().collect::<Vec<_>>();
        if fields.len() != 4 {
            continue;
        }
        let (Ok(pid), Ok(parent), Ok(cpu), Ok(rss_kib)) = (
            fields[0].parse::<u32>(), fields[1].parse::<u32>(), fields[2].parse::<f64>(), fields[3].parse::<u64>(),
        ) else {
            continue;
        };
        rows.push(ProcessRow { pid, parent, cpu_percent: cpu, rss_bytes: rss_kib.saturating_mul(1024) });
    }
    Ok(rows)
}

fn descendants(rows: &[ProcessRow], root: u32) -> Vec<ProcessRow> {
    let mut pids = BTreeSet::from([root]);
    loop {
        let before = pids.len();
        let children = rows.iter().filter(|row| pids.contains(&row.parent)).map(|row| row.pid).collect::<Vec<_>>();
        pids.extend(children);
        if pids.len() == before {
            break;
        }
    }
    rows.iter().filter(|row| pids.contains(&row.pid)).copied().collect()
}

fn workload_descendants(rows: &[ProcessRow], root: u32) -> Option<Vec<ProcessRow>> {
    rows.iter().any(|row| row.pid == root).then(|| descendants(rows, root))
}

#[cfg(target_os = "linux")]
fn linux_memory(frame: &mut HostFrame) {
    match std::fs::read_to_string("/proc/meminfo") {
        Ok(text) => {
            let entries = text.lines().filter_map(|line| {
                let (key, value) = line.split_once(':')?;
                let kib = value.split_whitespace().next()?.parse::<u64>().ok()?;
                Some((key, kib.saturating_mul(1024)))
            }).collect::<BTreeMap<_, _>>();
            frame.available_memory_bytes = entries.get("MemAvailable").copied();
            frame.swap_used_bytes = entries.get("SwapTotal").zip(entries.get("SwapFree")).map(|(total, free)| total.saturating_sub(*free));
        }
        Err(error) => frame.errors.push(format!("/proc/meminfo: {error}")),
    }
}

#[cfg(target_os = "linux")]
fn linux_pressure(frame: &mut HostFrame) {
    frame.cpu_pressure_some_micros = pressure_some("/proc/pressure/cpu", &mut frame.errors);
    frame.memory_pressure_some_micros = pressure_some("/proc/pressure/memory", &mut frame.errors);
    frame.io_pressure_some_micros = pressure_some("/proc/pressure/io", &mut frame.errors);
}

#[cfg(target_os = "linux")]
fn pressure_some(path: &str, errors: &mut Vec<String>) -> Option<u64> {
    match std::fs::read_to_string(path) {
        Ok(text) => text.lines().find_map(|line| {
            if !line.starts_with("some ") { return None; }
            line.split_whitespace().find_map(|field| field.strip_prefix("total=")?.parse::<u64>().ok())
        }),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => { errors.push(format!("{path}: {error}")); None }
    }
}

#[cfg(target_os = "linux")]
fn linux_cpu_counters() -> Result<(u64, u64), String> {
    let text = std::fs::read_to_string("/proc/stat").map_err(|error| format!("/proc/stat: {error}"))?;
    let line = text.lines().next().ok_or("/proc/stat has no aggregate CPU row")?;
    let values = line.split_whitespace().skip(1).map(str::parse::<u64>).collect::<Result<Vec<_>, _>>().map_err(|error| error.to_string())?;
    if values.len() < 4 {
        return Err("/proc/stat aggregate CPU row is incomplete".into());
    }
    let total = values.iter().copied().sum::<u64>();
    let idle = values[3].saturating_add(values.get(4).copied().unwrap_or(0));
    Ok((idle, total))
}

#[cfg(any(target_os = "linux", test))]
fn cpu_busy_percent(previous: (u64, u64), current: (u64, u64)) -> Option<f64> {
    let total = current.1.checked_sub(previous.1)?;
    let idle = current.0.checked_sub(previous.0)?;
    (total > 0).then_some((total.saturating_sub(idle) as f64) * 100.0 / total as f64)
}

fn load_average() -> Option<[f64; 3]> {
    #[cfg(target_os = "linux")]
    let text = std::fs::read_to_string("/proc/loadavg").ok()?;
    #[cfg(target_os = "macos")]
    let text = {
        let output = Command::new("sysctl").args(["-n", "vm.loadavg"]).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
        if !output.status.success() { return None; }
        String::from_utf8(output.stdout).ok()?
    };
    let values = text.split(|character: char| !(character.is_ascii_digit() || character == '.' || character == '-'))
        .filter(|field| !field.is_empty()).filter_map(|field| field.parse::<f64>().ok()).take(3).collect::<Vec<_>>();
    (values.len() == 3).then(|| [values[0], values[1], values[2]])
}

#[cfg(target_os = "macos")]
fn mac_memory_pressure() -> Option<String> {
    let output = Command::new("memory_pressure").arg("-Q").stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8(output.stdout).ok()?;
    text.lines().find_map(|line| line.strip_prefix("System-wide memory free percentage:").map(|value| value.trim().to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn process_tree_selection_includes_descendants_and_excludes_siblings() {
        let rows = [
            ProcessRow { pid: 10, parent: 1, cpu_percent: 1.0, rss_bytes: 10 },
            ProcessRow { pid: 11, parent: 10, cpu_percent: 2.0, rss_bytes: 20 },
            ProcessRow { pid: 12, parent: 11, cpu_percent: 3.0, rss_bytes: 30 },
            ProcessRow { pid: 13, parent: 1, cpu_percent: 4.0, rss_bytes: 40 },
        ];
        let rows = descendants(&rows, 10);
        assert_eq!(rows.iter().map(|row| row.pid).collect::<Vec<_>>(), vec![10, 11, 12]);
        assert_eq!(rows.iter().map(|row| row.rss_bytes).sum::<u64>(), 60);
    }

    #[test]
    fn workload_sampling_requires_a_live_root_process() {
        let rows = [
            ProcessRow { pid: 1, parent: 0, cpu_percent: 0.0, rss_bytes: 10 },
            ProcessRow { pid: 2, parent: 1, cpu_percent: 0.0, rss_bytes: 20 },
        ];
        assert!(workload_descendants(&rows, 0).is_none());
        assert!(workload_descendants(&rows, 99).is_none());
        assert_eq!(workload_descendants(&rows, 1).unwrap().iter().map(|row| row.pid).collect::<Vec<_>>(), vec![1, 2]);
    }

    #[test]
    fn host_cpu_deltas_ignore_idle_and_reject_missing_intervals() {
        assert_eq!(cpu_busy_percent((50, 100), (70, 150)), Some(60.0));
        assert_eq!(cpu_busy_percent((50, 100), (50, 100)), None);
    }
}
