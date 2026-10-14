//! Verification-only process-group reservation. Status collection must remain
//! enabled, with no later signal-policy mutation or foreign child reaper.

use std::io::{self, Read};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

pub(crate) const ANCHOR_MODE: &str = "__verification-peer-anchor";
pub(crate) const POLICY_PROBE_MODE: &str = "__verification-reaping-policy-probe";

/// Linux supervision requires an accessible, trusted kernel proc mount whose
/// identity links are not replaced during the invocation. Follow this kernel link
/// directly: an executable's filesystem name may have been unlinked or replaced,
/// while exec through this link retains the spawning process's executing inode.
/// Callers use it only under Linux admission; it is not a nomination or source
/// attestation. An unavailable link is an error, never a different-driver fallback.
pub(crate) fn executing_driver() -> &'static std::path::Path {
    std::path::Path::new("/proc/self/exe")
}

pub(crate) fn run_anchor() -> io::Result<()> {
    let mut buffer = [0_u8; 4096];
    let mut input = io::stdin().lock();
    while input.read(&mut buffer)? != 0 {}
    Ok(())
}

pub(crate) fn run_policy_probe() {}

#[derive(Debug)]
pub(crate) struct GroupFailure { diagnostic: String }

impl GroupFailure {
    pub(crate) fn diagnostic(&self) -> &str { &self.diagnostic }
}

enum Policy { Unconfigured, Checking, Verified, Failed, Closed }
enum SignalPermit {
    Available,
    Running,
    Pending { helper:ChildCleanup,anchor:Child,input:ChildStdin },
}
enum ChildCleanup { ObserveOnly(Child), Owned(Child) }
enum Worker { Unit(JoinHandle<()>), Result(JoinHandle<Result<(),String>>) }

struct InvocationState {
    policy: Policy,
    signal: SignalPermit,
    children: Vec<(String,ChildCleanup)>,
    workers: Vec<(String,Worker)>,
    failures: Vec<String>,
}

/// The outer CLI retains this owner until final error presentation and shutdown.
/// Diagnostics do not own resources: pending resources stay here even if a caller
/// maps a GroupFailure to its existing string or domain-specific error type.
pub(crate) struct InvocationOwner {
    shared: Arc<Mutex<InvocationState>>,
    cleanup_budget: Duration,
}

impl InvocationOwner {
    pub(crate) fn new(cleanup_budget: Duration) -> Self {
        Self { shared: Arc::new(Mutex::new(InvocationState {
            policy:Policy::Unconfigured,signal:SignalPermit::Available,
            children:Vec::new(),workers:Vec::new(),failures:Vec::new(),
        })),cleanup_budget }
    }

    pub(crate) fn configure_reaping(&self,execution_budget:Duration) -> Result<ReapingGuard<'_>,GroupFailure> {
        // Other targets need a separately audited descriptor-creation/spawn order.
        // Linux creates the private pipes atomically with close-on-exec.
        if !cfg!(target_os="linux") {
            return Err(self.failure("unsupported child supervision target: descriptor spawn ordering is only audited on Linux".into()));
        }
        let mut command = Command::new(executing_driver());
        command.arg(POLICY_PROBE_MODE).env_clear()
            .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        self.configure_command(command,execution_budget)
    }

    fn failure(&self,diagnostic:String) -> GroupFailure {
        let mut state = self.shared.lock().expect("child owner poisoned");
        state.policy = Policy::Failed;
        state.failures.push(diagnostic.clone());
        GroupFailure { diagnostic }
    }

    fn configure_command(&self,mut command:Command,budget:Duration) -> Result<ReapingGuard<'_>,GroupFailure> {
        {
            let mut state = self.shared.lock().expect("child owner poisoned");
            if !matches!(state.policy,Policy::Unconfigured) {
                drop(state);
                return Err(self.failure("child reaping policy may be configured only once per invocation".into()));
            }
            state.policy=Policy::Checking;
        }
        let mut child = command.spawn().map_err(|error| self.failure(format!("cannot launch policy probe: {error}")))?;
        match observe(&mut child,budget) {
            Ok(status) if status.success() => {
                let mut state=self.shared.lock().expect("child owner poisoned");
                if !matches!(state.policy,Policy::Checking) {
                    drop(state);
                    return Err(self.failure("invocation closed during policy configuration".into()));
                }
                state.policy = Policy::Verified;
                Ok(ReapingGuard { shared:self.shared.clone(),cleanup_budget:self.cleanup_budget,invocation:std::marker::PhantomData })
            }
            Ok(status) => Err(self.failure(format!("policy probe exited with {status}; group workflows are unsupported"))),
            Err(error) => {
                self.shared.lock().expect("child owner poisoned").children.push(("policy probe".into(),ChildCleanup::ObserveOnly(child)));
                Err(self.failure(format!("policy probe {error}; group workflows are unsupported")))
            }
        }
    }

    /// One bounded shutdown pass never restores configuration or launches groups.
    /// Unknown-policy and lost-wait-ownership children are observe-only. All
    /// unresolved handles remain in this owner, not detached on a timeout.
    pub(crate) fn shutdown(&mut self) -> Result<(),String> {
        let deadline = Instant::now()+self.cleanup_budget;
        let (mut children,mut workers,signal) = {
            let mut state = self.shared.lock().expect("child owner poisoned");
            state.policy=Policy::Closed;
            let signal = match std::mem::replace(&mut state.signal,SignalPermit::Running) {
                SignalPermit::Pending { helper,anchor,input } => Some((helper,anchor,input)),
                previous => { state.signal=previous; None },
            };
            (std::mem::take(&mut state.children),std::mem::take(&mut state.workers),signal)
        };
        if let Some((helper,anchor,input)) = signal {
            // A helper may not have reached its numeric signal yet. Reserve the
            // anchor ID until the helper is actually reaped, even during failure.
            match cleanup_child(helper,deadline.saturating_duration_since(Instant::now())) {
                Ok(()) => { drop(input); children.push(("group anchor".into(),ChildCleanup::Owned(anchor))); },
                Err((helper,error)) => {
                    diagnostics_for_pending_helper(&self.shared,error);
                    self.shared.lock().expect("child owner poisoned").signal=SignalPermit::Pending { helper,anchor,input };
                },
            }
        }
        let mut pending = Vec::new();
        let mut diagnostics = Vec::new();
        for (label,child) in children.drain(..) {
            match cleanup_child(child,deadline.saturating_duration_since(Instant::now())) {
                Ok(()) => {},
                Err((child,error)) => { diagnostics.push(format!("{label}: {error}")); pending.push((label,child)); },
            }
        }
        let mut pending_workers = Vec::new();
        for (label,worker) in workers.drain(..) {
            while !worker.is_finished() && Instant::now()<deadline { std::thread::yield_now(); }
            if worker.is_finished() {
                if let Err(error) = worker.join() { diagnostics.push(format!("{label}: {error}")); }
            } else {
                diagnostics.push(format!("{label}: pipe worker still pending at shutdown"));
                pending_workers.push((label,worker));
            }
        }
        let mut state = self.shared.lock().expect("child owner poisoned");
        state.children.extend(pending);
        state.workers.extend(pending_workers);
        state.failures.extend(diagnostics);
        if state.failures.is_empty() { Ok(()) } else { Err(state.failures.join("; ")) }
    }

    pub(crate) fn ensure_active(&self) -> Result<(),String> {
        ensure_active(&self.shared).map_err(|error| error.diagnostic)
    }

    #[cfg(test)]
    fn configure_test(&self,command:Command,budget:Duration) -> Result<ReapingGuard<'_>,GroupFailure> { self.configure_command(command,budget) }
    #[cfg(test)]
    fn pending_count(&self) -> usize {
        let state = self.shared.lock().unwrap();
        state.children.len()+state.workers.len()+2*usize::from(matches!(state.signal,SignalPermit::Pending { .. }))
    }
    #[cfg(test)]
    fn release_test_probe(&self) {
        let mut state = self.shared.lock().unwrap();
        for (_,child) in &mut state.children {
            if let ChildCleanup::ObserveOnly(child) = child { child.stdin.take(); }
        }
    }
}

fn diagnostics_for_pending_helper(shared:&Arc<Mutex<InvocationState>>,error:String) {
    shared.lock().expect("child owner poisoned").failures.push(format!("pending signal helper: {error}; anchor remains unreaped"));
}

impl Worker {
    fn is_finished(&self) -> bool { match self { Self::Unit(worker)=>worker.is_finished(),Self::Result(worker)=>worker.is_finished() } }
    fn join(self) -> Result<(),String> {
        match self {
            Self::Unit(worker)=>worker.join().map_err(|_| "pipe worker panicked".into()),
            Self::Result(worker)=>worker.join().map_err(|_| "pipe worker panicked".to_string())?,
        }
    }
}

enum WaitFailure { Deadline, Ownership(io::Error) }

impl std::fmt::Display for WaitFailure {
    fn fmt(&self,formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Deadline=>formatter.write_str("did not exit before the deadline"),
            Self::Ownership(error)=>write!(formatter,"wait failed: {error}"),
        }
    }
}

fn observe(child:&mut Child,budget:Duration) -> Result<std::process::ExitStatus,WaitFailure> {
    let deadline = Instant::now()+budget;
    loop {
        match child.try_wait() {
            Ok(Some(status))=>return Ok(status),
            Ok(None) if Instant::now()<deadline=>std::thread::yield_now(),
            Ok(None)=>return Err(WaitFailure::Deadline),
            Err(error)=>return Err(WaitFailure::Ownership(error)),
        }
    }
}

fn cleanup_child(child:ChildCleanup,budget:Duration) -> Result<(),(ChildCleanup,String)> {
    let (mut child,known) = match child { ChildCleanup::ObserveOnly(child)=>(child,false),ChildCleanup::Owned(child)=>(child,true) };
    match child.try_wait() {
        Ok(Some(_))=>return Ok(()),
        Err(error)=>return Err((ChildCleanup::ObserveOnly(child),format!("wait ownership lost: {error}"))),
        Ok(None)=>{},
    }
    if known {
        if let Err(error) = child.kill() { return Err((ChildCleanup::Owned(child),format!("owned child termination: {error}"))); }
    }
    match observe(&mut child,budget) {
        Ok(_)=>Ok(()),
        Err(error)=>{
            let retained=if known && matches!(error,WaitFailure::Deadline) { ChildCleanup::Owned(child) } else { ChildCleanup::ObserveOnly(child) };
            Err((retained,error.to_string()))
        },
    }
}

fn ensure_active(shared:&Arc<Mutex<InvocationState>>) -> Result<(),GroupFailure> {
    let state=shared.lock().expect("child owner poisoned");
    if active(&state) {
        Ok(())
    } else { Err(GroupFailure { diagnostic:"child supervision is terminally unavailable; pending cleanup forbids a new phase or group".into() }) }
}

fn active(state:&InvocationState) -> bool {
    matches!(state.policy,Policy::Verified) && state.failures.is_empty() && matches!(state.signal,SignalPermit::Available)
}

fn launch_failure(shared:&Arc<Mutex<InvocationState>>,diagnostic:String) -> GroupFailure {
    let mut state=shared.lock().expect("child owner poisoned");
    state.policy=Policy::Failed;
    state.failures.push(diagnostic.clone());
    GroupFailure { diagnostic }
}

#[derive(Clone)]
pub(crate) struct ReapingGuard<'invocation> {
    shared:Arc<Mutex<InvocationState>>,
    cleanup_budget:Duration,
    invocation:std::marker::PhantomData<&'invocation InvocationOwner>,
}

impl std::fmt::Debug for ReapingGuard<'_> {
    fn fmt(&self,formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result { formatter.write_str("ReapingGuard") }
}

impl<'invocation> ReapingGuard<'invocation> {
    pub(crate) fn spawn_anchor(&self) -> Result<ReservedChildGroup<'invocation>,GroupFailure> {
        let mut command=Command::new(executing_driver());
        command.arg(ANCHOR_MODE).env_clear().stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null());
        self.spawn_anchor_command(command)
    }

    fn spawn_anchor_command(&self,mut command:Command) -> Result<ReservedChildGroup<'invocation>,GroupFailure> {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
        let mut anchor={
            let state=self.shared.lock().expect("child owner poisoned");
            if !active(&state) { return Err(GroupFailure { diagnostic:"child supervision is terminally unavailable".into() }); }
            let launched=command.spawn();
            drop(state);
            launched.map_err(|error|launch_failure(&self.shared,format!("cannot launch group anchor: {error}")))?
        };
        let input=anchor.stdin.take().expect("anchor stdin must be piped");
        Ok(ReservedChildGroup { shared:self.shared.clone(),cleanup_budget:self.cleanup_budget,state:GroupState::Reserved { anchor,input },
            invocation:std::marker::PhantomData, #[cfg(test)] signal_test:None })
    }

    /// Adapters transfer an unresolved member before formatting their own error.
    pub(crate) fn retain_member(&self,child:Child,label:&str) {
        retain_child(&self.shared,label,ChildCleanup::Owned(child));
    }

    pub(crate) fn retain_unwaitable_member(&self,child:Child,label:&str) {
        retain_child(&self.shared,label,ChildCleanup::ObserveOnly(child));
    }

    pub(crate) fn ensure_active(&self) -> Result<(),String> {
        ensure_active(&self.shared).map_err(|error| error.diagnostic)
    }

    pub(crate) fn retain_result_worker(&self,worker:JoinHandle<Result<(),String>>,label:&str) {
        retain_worker(&self.shared,label,Worker::Result(worker));
    }

    pub(crate) fn retain_unit_worker(&self,worker:JoinHandle<()>,label:&str) {
        retain_worker(&self.shared,label,Worker::Unit(worker));
    }

    /// A fully observed cleanup error still fences later effectful phases. Keep
    /// it for outer presentation even when no live handle remains to transfer.
    pub(crate) fn record_cleanup_failure(&self,diagnostic:&str) {
        let mut state=self.shared.lock().expect("child owner poisoned");
        state.policy=Policy::Failed;
        if !state.failures.iter().any(|failure|failure==diagnostic) {
            state.failures.push(diagnostic.into());
        }
    }

    #[cfg(test)]
    pub(crate) fn test_guard(owner:&'invocation InvocationOwner) -> Self {
        let mut command=Command::new("/bin/sh");
        command.args(["-c","exit 0"]);
        owner.configure_command(command,Duration::from_secs(1)).unwrap()
    }

    #[cfg(test)]
    pub(crate) fn spawn_test_anchor(&self,mut command:Command) -> Result<ReservedChildGroup<'invocation>,GroupFailure> {
        command.stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null());
        self.spawn_anchor_command(command)
    }
}

fn retain_child(shared:&Arc<Mutex<InvocationState>>,label:&str,child:ChildCleanup) {
    let mut state=shared.lock().expect("child owner poisoned");
    state.policy=Policy::Failed;
    state.failures.push(format!("{label}: cleanup remains pending"));
    state.children.push((label.into(),child));
}

fn retain_worker(shared:&Arc<Mutex<InvocationState>>,label:&str,worker:Worker) {
    let mut state=shared.lock().expect("child owner poisoned");
    state.policy=Policy::Failed;
    state.failures.push(format!("{label}: cleanup remains pending"));
    state.workers.push((label.into(),worker));
}

enum GroupState {
    Reserved { anchor:Child,input:ChildStdin },
    Consumed { outcome:Result<(),String> },
}

pub(crate) struct ReservedChildGroup<'invocation> {
    shared:Arc<Mutex<InvocationState>>,
    cleanup_budget:Duration,
    state:GroupState,
    invocation:std::marker::PhantomData<&'invocation InvocationOwner>,
    #[cfg(test)]
    signal_test:Option<Command>,
}

impl std::fmt::Debug for ReservedChildGroup<'_> {
    fn fmt(&self,formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result { formatter.write_str("ReservedChildGroup") }
}

impl ReservedChildGroup<'_> {
    #[cfg(test)]
    pub(crate) fn set_signal_test(&mut self,command:Command) {
        self.signal_test=Some(command);
    }

    pub(crate) fn spawn_member(&mut self,command:&mut Command) -> Result<Child,GroupFailure> {
        use std::os::unix::process::CommandExt;
        let GroupState::Reserved { anchor,.. }=&self.state else { return Err(GroupFailure { diagnostic:"group reservation is consumed".into() }); };
        let group=i32::try_from(anchor.id()).map_err(|_| launch_failure(&self.shared,"anchor group exceeds signed PID range".into()))?;
        let state=self.shared.lock().expect("child owner poisoned");
        if !active(&state) { return Err(GroupFailure { diagnostic:"child supervision is terminally unavailable".into() }); }
        let launched=command.process_group(group).spawn();
        drop(state);
        launched.map_err(|error|launch_failure(&self.shared,format!("cannot start group member: {error}")))
    }

    pub(crate) fn terminate(&mut self) -> Result<(),GroupFailure> {
        let previous=std::mem::replace(&mut self.state,GroupState::Consumed { outcome:Err("group cleanup interrupted".into()) });
        let GroupState::Reserved { anchor,input }=previous else {
            self.state=previous;
            let GroupState::Consumed { outcome }=&self.state else { unreachable!() };
            return outcome.clone().map_err(|diagnostic| GroupFailure { diagnostic });
        };
        let outcome=self.signal_once(anchor,input);
        if let Err(error)=&outcome {
            let mut state=self.shared.lock().expect("child owner poisoned");
            state.policy=Policy::Failed;
            state.failures.push(error.clone());
        }
        self.state=GroupState::Consumed { outcome:outcome.clone() };
        outcome.map_err(|diagnostic| GroupFailure { diagnostic })
    }

    fn signal_once(&mut self,anchor:Child,input:ChildStdin) -> Result<(),String> {
        let group=anchor.id();
        let permitted={
            let mut state=self.shared.lock().expect("child owner poisoned");
            if !matches!(state.policy,Policy::Closed) && matches!(state.signal,SignalPermit::Available) {
                state.signal=SignalPermit::Running;
                true
            } else { false }
        };
        if !permitted {
            return self.cleanup_anchor(anchor,input,Err("group signal helper permit unavailable; reservation consumed without another helper".into()));
        }
        self.signal_command(anchor,input,group)
    }

    fn signal_command(&mut self,anchor:Child,input:ChildStdin,group:u32) -> Result<(),String> {
        let mut command=Command::new("/bin/kill");
        command.args(["-KILL",&format!("-{group}")]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        #[cfg(test)]
        if let Some(test)=self.signal_test.take() { command=test; }
        let launched=command.spawn();
        let result=match launched {
            Err(error)=>Err(format!("cannot launch group signal helper: {error}")),
            Ok(mut helper)=>match observe(&mut helper,self.cleanup_budget) {
                Ok(status) if status.success()=>Ok(()),
                Ok(status)=>Err(format!("group signal helper exited with {status}")),
                Err(error)=>{
                    // Retain a timed-out helper rather than launching a replacement.
                    let mut state=self.shared.lock().expect("child owner poisoned");
                    let helper=if matches!(error,WaitFailure::Deadline) { ChildCleanup::Owned(helper) } else { ChildCleanup::ObserveOnly(helper) };
                    state.signal=SignalPermit::Pending { helper,anchor,input };
                    return Err(format!("group signal helper {error}; retained until invocation shutdown"));
                },
            },
        };
        {
            let mut state=self.shared.lock().expect("child owner poisoned");
            if let Err(error)=&result {
                state.policy=Policy::Failed;
                state.failures.push(error.clone());
            }
            // Release the permit and fence a failure in the same critical section;
            // no concurrent group may slip into a new phase after a failed helper.
            state.signal=SignalPermit::Available;
        }
        self.cleanup_anchor(anchor,input,result)
    }

    fn cleanup_anchor(&self,anchor:Child,input:ChildStdin,result:Result<(),String>) -> Result<(),String> {
        // The anchor is never polled/reaped until its numeric helper is reaped,
        // or no helper was launched. Consumed group authority is never retried.
        drop(input);
        match cleanup_child(ChildCleanup::Owned(anchor),self.cleanup_budget) {
            Ok(())=>result,
            Err((child,error))=>{
                retain_child(&self.shared,"group anchor",child);
                Err(match result { Ok(())=>error,Err(primary)=>format!("{primary}; {error}") })
            },
        }
    }
}

impl Drop for ReservedChildGroup<'_> {
    fn drop(&mut self) { let _=self.terminate(); }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn executing_origin_control(change:&str,phase:&str) {
        let original=executing_driver();
        let source=if let Some(manifest)=option_env!("CARGO_MANIFEST_DIR") {
            std::path::PathBuf::from(manifest).join("src/child_group.rs")
        } else { std::env::current_dir().unwrap().join(file!()) }.canonicalize().unwrap();
        let root=source.parent().unwrap().parent().unwrap().parent().unwrap().parent().unwrap();
        let directory=root.join(format!(".work/tmp/executing-origin-{}-{change}-{phase}",std::process::id()));
        std::fs::create_dir(&directory).unwrap();
        let copied=directory.join("running-driver");
        std::fs::copy(&original,&copied).unwrap();
        let module=module_path!().split_once("::").unwrap().1;
        let selected=format!("{module}::executing_origin_inner");
        let output=Command::new(&copied).args(["--ignored","--exact",&selected,"--nocapture"])
            .env("A2_TEST_ORIGIN_CHANGE",change).env("A2_TEST_ORIGIN_PHASE",phase)
            .env("A2_TEST_ORIGIN_PATH",&copied).output().unwrap();
        for file in ["running-driver","replacement","renamed-driver"] {
            let path=directory.join(file);
            if path.exists() { std::fs::remove_file(path).unwrap(); }
        }
        std::fs::remove_dir(&directory).unwrap();
        assert!(output.status.success(),"owned executing-inode control failed: {output:?}");
        assert!(String::from_utf8(output.stdout).unwrap().contains(&format!("test {selected} ... ok")));
    }

    #[test]
    fn policy_probe_uses_executing_inode_after_atomic_replacement() { executing_origin_control("replace","probe"); }

    #[test]
    fn anchor_uses_executing_inode_after_atomic_replacement() { executing_origin_control("replace","anchor"); }

    #[test]
    fn policy_probe_uses_executing_inode_after_unlink() { executing_origin_control("unlink","probe"); }

    #[test]
    fn anchor_uses_executing_inode_after_unlink() { executing_origin_control("unlink","anchor"); }

    #[test]
    fn renamed_executing_inode_is_a_real_pass_control() { executing_origin_control("rename","anchor"); }

    #[test]
    #[ignore = "only selected by the owned copied-executable filesystem controls"]
    fn executing_origin_inner() {
        use std::os::unix::fs::MetadataExt;
        let path=std::path::PathBuf::from(std::env::var_os("A2_TEST_ORIGIN_PATH").unwrap());
        let change=std::env::var("A2_TEST_ORIGIN_CHANGE").unwrap();
        let phase=std::env::var("A2_TEST_ORIGIN_PHASE").unwrap();
        let original=std::fs::read(&path).unwrap();
        let original_metadata=std::fs::metadata("/proc/self/exe").unwrap();
        assert_eq!(original,std::fs::read("/proc/self/exe").unwrap());
        assert_eq!(original_metadata.ino(),std::fs::metadata(&path).unwrap().ino());
        let mut invocation=owner();
        let guard=if phase=="anchor" { Some(invocation.configure_reaping(Duration::from_secs(1)).unwrap()) } else { None };
        match change.as_str() {
            "replace"=>{
                let replacement=path.with_file_name("replacement");
                std::fs::copy("/bin/sh",&replacement).unwrap();
                std::fs::rename(&replacement,&path).unwrap();
                assert_ne!(original,std::fs::read(&path).unwrap());
                assert_ne!(original_metadata.ino(),std::fs::metadata(&path).unwrap().ino());
            },
            "unlink"=>std::fs::remove_file(&path).unwrap(),
            "rename"=>std::fs::rename(&path,path.with_file_name("renamed-driver")).unwrap(),
            _=>panic!("unknown owned filesystem control"),
        }
        let current_metadata=std::fs::metadata("/proc/self/exe").unwrap();
        assert_eq!((original_metadata.dev(),original_metadata.ino()),(current_metadata.dev(),current_metadata.ino()));
        assert_eq!(original,std::fs::read("/proc/self/exe").unwrap(),"the actual running image retains the exact original bytes");
        if let Some(guard)=guard {
            let mut group=guard.spawn_anchor().unwrap();
            let mut member=group.spawn_member(&mut shell("exit 0")).unwrap();
            assert!(member.wait().unwrap().success());
            group.terminate().unwrap();
            drop(group);
            drop(guard);
        } else {
            let guard=invocation.configure_reaping(Duration::from_secs(1)).unwrap();
            drop(guard);
        }
        invocation.shutdown().unwrap();
    }

    fn shell(script: &str) -> Command {
        let mut command = Command::new("/bin/sh");
        command.arg("-c").arg(script);
        command
    }

    fn owner() -> InvocationOwner { InvocationOwner::new(Duration::from_millis(100)) }

    fn guard(owner: &InvocationOwner) -> ReapingGuard<'_> {
        owner.configure_test(shell("exit 0"), Duration::from_secs(1)).unwrap()
    }

    #[test]
    fn policy_collects_real_zero_and_rejects_nonzero() {
        let mut invocation = owner();
        let verified = guard(&invocation);
        let mut group = verified.spawn_test_anchor(shell("IFS= read -r blocked")).unwrap();
        let mut member = group.spawn_member(&mut shell("exit 0")).unwrap();
        assert!(member.wait().unwrap().success());
        group.terminate().unwrap();
        drop(group);
        drop(verified);
        invocation.shutdown().unwrap();

        let mut rejected = owner();
        assert!(rejected.configure_test(shell("exit 7"),Duration::from_secs(1)).is_err());
        assert!(rejected.shutdown().is_err());
    }

    #[test]
    fn shutdown_requires_releasing_capabilities_and_stays_closed() {
        let mut invocation=owner();
        let verified=guard(&invocation);
        let group=verified.spawn_test_anchor(shell("IFS= read -r blocked")).unwrap();
        drop(group);
        drop(verified);
        invocation.shutdown().unwrap();
        assert!(invocation.ensure_active().is_err());
        assert!(invocation.configure_test(shell("exit 0"),Duration::from_secs(1)).is_err());
    }

    #[test]
    fn policy_timeout_retains_unknown_child_without_signaling() {
        let mut invocation = owner();
        let mut probe = shell("IFS= read -r release; exit 0");
        probe.stdin(Stdio::piped());
        let error = invocation.configure_test(probe,Duration::from_millis(10)).unwrap_err();
        assert!(error.diagnostic().contains("deadline"));
        assert_eq!(invocation.pending_count(),1);
        // This is a test-owned pipe release, not a PID signal under unknown policy.
        invocation.release_test_probe();
        assert!(invocation.shutdown().is_err());
        assert_eq!(invocation.pending_count(),0);
    }

    #[test]
    fn anchor_exit_still_reserves_group_until_member_cleanup() {
        let mut invocation = owner();
        let verified = guard(&invocation);
        let mut group = verified.spawn_test_anchor(shell("exit 0")).unwrap();
        // Do not poll/reap the exited anchor. Its zombie still reserves the ID.
        let mut member = group.spawn_member(&mut shell("exit 0")).unwrap();
        assert!(member.wait().unwrap().success());
        group.terminate().unwrap();
        group.terminate().unwrap();
        drop(group);
        drop(verified);
        invocation.shutdown().unwrap();
    }

    #[test]
    fn pending_helper_keeps_anchor_and_blocks_other_groups_and_drop() {
        let mut invocation=owner();
        let verified=guard(&invocation);
        let mut first=verified.spawn_test_anchor(shell("IFS= read -r blocked")).unwrap();
        let mut second=verified.spawn_test_anchor(shell("IFS= read -r blocked")).unwrap();
        let mut helper=shell("IFS= read -r blocked");
        helper.stdin(Stdio::piped());
        first.signal_test=Some(helper);
        let error=first.terminate().unwrap_err();
        assert!(error.diagnostic().contains("retained"));
        assert_eq!(invocation.pending_count(),2);
        assert!(verified.spawn_test_anchor(shell("exit 0")).is_err());
        assert_eq!(first.terminate().unwrap_err().diagnostic(),error.diagnostic());
        assert!(second.terminate().unwrap_err().diagnostic().contains("permit unavailable"));
        drop(first);
        drop(second);
        drop(verified);
        assert_eq!(invocation.pending_count(),2);
        assert!(invocation.shutdown().is_err());
        assert_eq!(invocation.pending_count(),0);
    }

    #[test]
    fn retained_workers_are_joined_and_failure_is_not_erased_by_diagnostic() {
        let mut invocation=owner();
        let verified=guard(&invocation);
        let (release,wait)=std::sync::mpsc::channel();
        verified.retain_result_worker(std::thread::spawn(move || {
            wait.recv().unwrap();
            Err("actual retained worker failure".into())
        }),"reader");
        assert!(invocation.ensure_active().is_err());
        assert_eq!(invocation.pending_count(),1);
        release.send(()).unwrap();
        drop(verified);
        assert!(invocation.shutdown().unwrap_err().contains("actual retained worker failure"));
        assert_eq!(invocation.pending_count(),0);
    }

    #[test]
    fn policy_rejects_real_inherited_autoreaping() {
        let executable=std::env::current_exe().unwrap();
        let module=module_path!().split_once("::").expect("test module has a crate prefix").1;
        let selected=format!("{module}::policy_autoreap_child");
        let output=Command::new("/bin/bash")
            .args(["-c","trap '' CHLD; exec \"$1\" --ignored --exact \"$2\" --nocapture","owned-policy-harness"])
            .arg(executable).arg(&selected).output().unwrap();
        assert!(output.status.success(),"owned auto-reap probe failed: {:?}",output);
        let stdout=String::from_utf8(output.stdout).unwrap();
        assert!(stdout.contains(&format!("test {selected} ... ok")),"the real selected inner control must run: {stdout}");
    }

    #[test]
    #[ignore = "only launched by owned subprocess with inherited SIGCHLD ignore"]
    fn policy_autoreap_child() {
        let mut invocation=owner();
        let error=invocation.configure_test(shell("exit 0"),Duration::from_secs(1)).unwrap_err();
        assert!(error.diagnostic().contains("wait failed"));
        let state=invocation.shared.lock().unwrap();
        assert!(matches!(state.children.as_slice(),[(_,ChildCleanup::ObserveOnly(_))]));
        assert!(matches!(state.signal,SignalPermit::Available));
        drop(state);
        assert!(invocation.shutdown().is_err());
    }

    #[test]
    fn member_does_not_inherit_anchor_keepalive_descriptor() {
        use std::os::fd::AsRawFd;
        let mut invocation=owner();
        let verified=guard(&invocation);
        let mut group=verified.spawn_test_anchor(shell("IFS= read -r blocked")).unwrap();
        let GroupState::Reserved { input,.. }=&group.state else { unreachable!() };
        let keepalive=std::fs::read_link(format!("/proc/self/fd/{}",input.as_raw_fd())).unwrap();
        let mut command=shell("for fd in /proc/self/fd/*; do readlink \"$fd\" || :; done");
        command.stdout(Stdio::piped());
        let member=group.spawn_member(&mut command).unwrap();
        let output=member.wait_with_output().unwrap();
        assert!(output.status.success());
        assert!(!String::from_utf8(output.stdout).unwrap().lines().any(|line| std::path::Path::new(line)==keepalive));
        group.terminate().unwrap();
        drop(group);
        drop(verified);
        invocation.shutdown().unwrap();
    }

    #[test]
    fn member_launch_failure_cleans_anchor_and_forbids_continuation() {
        let mut invocation=owner();
        let verified=guard(&invocation);
        let mut group=verified.spawn_test_anchor(shell("IFS= read -r blocked")).unwrap();
        assert!(group.spawn_member(&mut Command::new("/no-such-test-owned-executable")).is_err());
        group.terminate().unwrap();
        assert!(verified.spawn_test_anchor(shell("exit 0")).is_err());
        drop(group);
        drop(verified);
        assert!(invocation.shutdown().is_err());
        assert_eq!(invocation.pending_count(),0);
    }

    #[test]
    fn retained_unit_worker_panic_remains_a_cleanup_failure() {
        let mut invocation=owner();
        let verified=guard(&invocation);
        verified.retain_unit_worker(std::thread::spawn(||panic!("owned worker panic")),"stdout reader");
        drop(verified);
        assert!(invocation.shutdown().unwrap_err().contains("pipe worker panicked"));
        assert_eq!(invocation.pending_count(),0);
    }

    #[test]
    fn closed_state_defensively_consumes_group_without_launching_helper() {
        let mut invocation=owner();
        let verified=guard(&invocation);
        let mut group=verified.spawn_test_anchor(shell("IFS= read -r blocked")).unwrap();
        // Only this private effect test can force Closed with a live capability.
        // Ordinary consumers cannot mutably shut down its borrowed owner.
        invocation.shared.lock().unwrap().policy=Policy::Closed;
        group.signal_test=Some(Command::new("/no-such-owned-test-helper"));
        let failure=group.terminate().unwrap_err();
        assert!(failure.diagnostic().contains("permit unavailable"));
        assert!(!failure.diagnostic().contains("cannot launch"));
        assert!(group.signal_test.is_some(),"the controlled launch effect was not consumed");
        drop(group);
        drop(verified);
        assert!(invocation.shutdown().is_err());
    }

    #[test]
    fn live_group_statically_prevents_invocation_shutdown() {
        let compiler=std::env::var_os("A2_TEST_RUSTC").or_else(||option_env!("RUSTC").map(Into::into))
            .expect("compile-negative control requires the actual compiler in A2_TEST_RUSTC");
        let source=if let Some(manifest)=option_env!("CARGO_MANIFEST_DIR") {
            std::path::PathBuf::from(manifest).join("src/child_group.rs")
        } else { std::env::current_dir().unwrap().join(file!()) }.canonicalize().unwrap();
        let root=source.parent().unwrap().parent().unwrap().parent().unwrap().parent().unwrap();
        let directory=root.join(format!(".work/tmp/child-group-shutdown-ui-{}",std::process::id()));
        std::fs::create_dir(&directory).unwrap();
        let input=directory.join("live_group.rs");
        std::fs::write(&input,format!(r#"
#[path={source:?}] mod child_group;
fn main() {{
    let mut owner=child_group::InvocationOwner::new(std::time::Duration::from_secs(1));
    let guard=owner.configure_reaping(std::time::Duration::from_secs(1)).unwrap();
    let mut group=guard.spawn_anchor().unwrap();
    owner.shutdown().unwrap();
    group.terminate().unwrap();
}}
"#,source=source.to_str().unwrap())).unwrap();
        let output=Command::new(compiler).arg("--edition=2024").arg(&input)
            .arg("--out-dir").arg(&directory).output().unwrap();
        assert!(!output.status.success(),"live group must make shutdown unrepresentable");
        assert!(String::from_utf8(output.stderr).unwrap().contains("E0502"));
        std::fs::remove_file(&input).unwrap();
        std::fs::remove_dir(&directory).unwrap();
    }

    #[test]
    fn completed_cleanup_failure_survives_without_pending_handles() {
        let mut invocation=owner();
        let verified=guard(&invocation);
        verified.record_cleanup_failure("observed joined-reader failure");
        assert!(verified.ensure_active().is_err());
        assert_eq!(invocation.pending_count(),0);
        drop(verified);
        assert!(invocation.shutdown().unwrap_err().contains("observed joined-reader failure"));
    }
}
