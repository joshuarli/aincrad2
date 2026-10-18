use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::os::unix::fs::{FileTypeExt, MetadataExt, PermissionsExt};
use std::net::Shutdown;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;
use a2_server::bridge::{BridgeError, BridgeErrorCategory, BridgeRequest, BridgeResponse, BRIDGE_DEADLINE_MILLIS, BRIDGE_PROTOCOL, MAX_BRIDGE_REQUESTS};

const READERS: usize = 4;

struct QueuedStream {
    id: u64,
    stream: UnixStream,
}

pub struct IncomingRequest {
    pub id: u64,
    pub stream: UnixStream,
    pub request: Result<BridgeRequest, BridgeError>,
}

pub struct BridgeSocket {
    path: PathBuf,
    device: u64,
    inode: u64,
    stopping: Arc<AtomicBool>,
    pending: Arc<AtomicUsize>,
    active: Arc<Mutex<BTreeMap<u64, UnixStream>>>,
    listener: Option<JoinHandle<()>>,
    readers: Vec<JoinHandle<()>>,
    received: Option<mpsc::Receiver<IncomingRequest>>,
    listener_errors: mpsc::Receiver<String>,
    #[cfg(test)]
    accepted: mpsc::Receiver<u64>,
    #[cfg(test)]
    reading: mpsc::Receiver<u64>,
}

impl BridgeSocket {
    pub fn bind(path: &Path, realm: &str) -> Result<Self, String> {
        let parent = path.parent().filter(|parent| !parent.as_os_str().is_empty()).ok_or("bridge socket path must have a parent directory")?;
        fs::create_dir_all(parent).map_err(|error| format!("cannot create bridge socket directory: {error}"))?;
        if let Ok(metadata) = fs::symlink_metadata(path) {
            if !metadata.file_type().is_socket() {
                return Err("bridge socket path already exists and is not a socket".into());
            }
            match UnixStream::connect(path) {
                Ok(_) => return Err("bridge socket is already in use".into()),
                Err(error) if matches!(error.kind(), io::ErrorKind::ConnectionRefused | io::ErrorKind::NotFound) => {
                    let current = fs::symlink_metadata(path).map_err(|remove| format!("cannot recheck stale bridge socket: {remove}"))?;
                    if current.dev() != metadata.dev() || current.ino() != metadata.ino() || !current.file_type().is_socket() {
                        return Err("bridge socket path changed while checking for a stale socket".into());
                    }
                    fs::remove_file(path).map_err(|remove| format!("cannot remove stale bridge socket: {remove}"))?;
                }
                Err(error) => return Err(format!("cannot inspect existing bridge socket: {error}")),
            }
        }
        let listener = UnixListener::bind(path).map_err(|error| format!("cannot bind bridge socket: {error}"))?;
        if let Err(error) = fs::set_permissions(path, fs::Permissions::from_mode(0o600)) {
            let _ = fs::remove_file(path);
            return Err(format!("cannot set bridge socket permissions: {error}"));
        }
        if let Err(error) = listener.set_nonblocking(true) {
            let _ = fs::remove_file(path);
            return Err(format!("cannot configure bridge socket: {error}"));
        }
        let metadata = match fs::symlink_metadata(path) {
            Ok(metadata) if metadata.file_type().is_socket() => metadata,
            Ok(_) => return Err("bridge socket path changed while binding".into()),
            Err(error) => {
                let _ = fs::remove_file(path);
                return Err(format!("cannot inspect bridge socket: {error}"));
            }
        };
        let (streams, stream_receiver) = mpsc::sync_channel::<QueuedStream>(MAX_BRIDGE_REQUESTS);
        let stream_receiver = Arc::new(Mutex::new(stream_receiver));
        let (responses, received) = mpsc::sync_channel::<IncomingRequest>(MAX_BRIDGE_REQUESTS);
        let (listener_error_sender, listener_errors) = mpsc::channel();
        let stopping = Arc::new(AtomicBool::new(false));
        let pending = Arc::new(AtomicUsize::new(0));
        let active = Arc::new(Mutex::new(BTreeMap::new()));
        #[cfg(test)]
        let (accepted_sender, accepted) = mpsc::channel();
        #[cfg(not(test))]
        let accepted_sender: Option<mpsc::Sender<u64>> = None;
        #[cfg(test)]
        let accepted_sender = Some(accepted_sender);
        #[cfg(test)]
        let (reading_sender, reading) = mpsc::channel();
        #[cfg(test)]
        let reading_sender = Some(reading_sender);
        #[cfg(not(test))]
        let reading_sender: Option<mpsc::Sender<u64>> = None;
        let mut readers = Vec::with_capacity(READERS);
        for _ in 0..READERS {
            let stream_receiver = Arc::clone(&stream_receiver);
            let responses = responses.clone();
            let active = Arc::clone(&active);
            let stopping = Arc::clone(&stopping);
            let pending = Arc::clone(&pending);
            let reading = reading_sender.clone();
            readers.push(thread::spawn(move || loop {
                let queued = match stream_receiver.lock().expect("bridge stream queue is not poisoned").recv() {
                    Ok(queued) => queued,
                    Err(_) => return,
                };
                if stopping.load(Ordering::Acquire) {
                    active.lock().expect("bridge active stream map is not poisoned").remove(&queued.id);
                    pending.fetch_sub(1, Ordering::AcqRel);
                    continue;
                }
                if let Some(reading) = &reading {
                    let _ = reading.send(queued.id);
                }
                let mut stream = queued.stream;
                let request = BridgeRequest::read_frame(&mut stream).map_err(|error| BridgeError::new(BridgeErrorCategory::InvalidInput, error.to_string()));
                if responses.send(IncomingRequest { id: queued.id, stream, request }).is_err() {
                    active.lock().expect("bridge active stream map is not poisoned").remove(&queued.id);
                    pending.fetch_sub(1, Ordering::AcqRel);
                    return;
                }
            }));
        }
        drop(responses);
        let listener_stopping = Arc::clone(&stopping);
        let listener_pending = Arc::clone(&pending);
        let listener_active = Arc::clone(&active);
        let next_id = Arc::new(AtomicU64::new(0));
        let listener_next_id = Arc::clone(&next_id);
        let listener_realm = realm.to_owned();
        let listener = thread::spawn(move || {
            while !listener_stopping.load(Ordering::Acquire) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        if listener_stopping.load(Ordering::Acquire) {
                            return;
                        }
                        let timeout = Duration::from_millis(BRIDGE_DEADLINE_MILLIS);
                        if let Err(error) = stream.set_read_timeout(Some(timeout)).and_then(|()| stream.set_write_timeout(Some(timeout))) {
                            let _ = listener_error_sender.send(format!("cannot set socket deadline: {error}"));
                            return;
                        }
                        let id = match listener_next_id.try_update(Ordering::AcqRel, Ordering::Acquire, |current| current.checked_add(1)) {
                            Ok(id) => id,
                            Err(_) => {
                                let _ = listener_error_sender.send("bridge request identifier exhausted".into());
                                return;
                            }
                        };
                        let tracked = match stream.try_clone() {
                            Ok(tracked) => tracked,
                            Err(error) => {
                                let _ = listener_error_sender.send(format!("cannot track active bridge connection: {error}"));
                                return;
                            }
                        };
                        let mut active = listener_active.lock().expect("bridge active stream map is not poisoned");
                        if listener_stopping.load(Ordering::Acquire) {
                            return;
                        }
                        active.insert(id, tracked);
                        drop(active);
                        let available = listener_pending.try_update(Ordering::AcqRel, Ordering::Acquire, |current| (current < MAX_BRIDGE_REQUESTS).then_some(current + 1)).is_ok();
                        if !available {
                            reply_busy(stream, &listener_realm);
                            listener_active.lock().expect("bridge active stream map is not poisoned").remove(&id);
                            continue;
                        }
                        match streams.try_send(QueuedStream { id, stream }) {
                            Ok(()) => {
                                if let Some(accepted) = &accepted_sender {
                                    let _ = accepted.send(id);
                                }
                            }
                            Err(mpsc::TrySendError::Full(queued)) => {
                                listener_active.lock().expect("bridge active stream map is not poisoned").remove(&id);
                                listener_pending.fetch_sub(1, Ordering::AcqRel);
                                reply_busy(queued.stream, &listener_realm);
                            }
                            Err(mpsc::TrySendError::Disconnected(queued)) => {
                                listener_active.lock().expect("bridge active stream map is not poisoned").remove(&id);
                                listener_pending.fetch_sub(1, Ordering::AcqRel);
                                let _ = listener_error_sender.send("bridge request readers stopped unexpectedly".into());
                                drop(queued);
                                return;
                            }
                        }
                    }
                    Err(error) if error.kind() == io::ErrorKind::WouldBlock => thread::sleep(Duration::from_millis(10)),
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                    Err(error) => {
                        let _ = listener_error_sender.send(format!("bridge listener stopped: {error}"));
                        return;
                    }
                }
            }
        });
        Ok(Self {
            path: path.to_owned(),
            device: metadata.dev(),
            inode: metadata.ino(),
            stopping,
            pending,
            active,
            listener: Some(listener),
            readers,
            received: Some(received),
            listener_errors,
            #[cfg(test)]
            accepted,
            #[cfg(test)]
            reading,
        })
    }

    pub fn try_receive(&self) -> Result<Option<IncomingRequest>, String> {
        match self.listener_errors.try_recv() {
            Ok(error) => return Err(error),
            Err(mpsc::TryRecvError::Disconnected) if !self.stopping.load(Ordering::Acquire) => return Err("bridge listener exited unexpectedly".into()),
            Err(mpsc::TryRecvError::Empty | mpsc::TryRecvError::Disconnected) => {}
        }
        match self.received.as_ref().ok_or("bridge response queue is closed")?.try_recv() {
            Ok(request) => Ok(Some(request)),
            Err(mpsc::TryRecvError::Empty) => Ok(None),
            Err(mpsc::TryRecvError::Disconnected) => Err("bridge request readers exited unexpectedly".into()),
        }
    }

    pub fn complete(&self, id: u64) -> Result<(), String> {
        let removed = self.active.lock().map_err(|_| "bridge active stream map is poisoned")?.remove(&id);
        if removed.is_none() {
            return Err("completed bridge request has no active connection".into());
        }
        self.pending.try_update(Ordering::AcqRel, Ordering::Acquire, |current| current.checked_sub(1)).map_err(|_| "bridge pending request count underflowed")?;
        Ok(())
    }

    pub fn close(&mut self) -> Result<(), String> {
        self.stopping.store(true, Ordering::Release);
        let mut failure = None;
        if let Ok(active) = self.active.lock() {
            for stream in active.values() {
                if let Err(error) = stream.shutdown(Shutdown::Both) {
                    if !matches!(error.kind(), io::ErrorKind::NotConnected | io::ErrorKind::BrokenPipe) && failure.is_none() {
                        failure = Some(format!("cannot close active bridge connection: {error}"));
                    }
                }
            }
        } else {
            failure = Some("bridge active stream map is poisoned".into());
        }
        if let Some(listener) = self.listener.take() {
            if listener.join().is_err() {
                failure = Some("bridge listener thread panicked".to_string());
            }
        }
        self.received.take();
        for reader in self.readers.drain(..) {
            if reader.join().is_err() && failure.is_none() {
                failure = Some("bridge request reader panicked".into());
            }
        }
        match fs::symlink_metadata(&self.path) {
            Ok(metadata) if metadata.file_type().is_socket() && metadata.dev() == self.device && metadata.ino() == self.inode => {
                if let Err(error) = fs::remove_file(&self.path) {
                    if failure.is_none() {
                        failure = Some(format!("cannot remove owned bridge socket: {error}"));
                    }
                }
            }
            Ok(_) => {
                if failure.is_none() {
                    failure = Some("bridge socket path was replaced before shutdown".into());
                }
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => {
                if failure.is_none() {
                    failure = Some(format!("cannot inspect bridge socket during shutdown: {error}"));
                }
            }
        }
        failure.map_or(Ok(()), Err)
    }
}

fn reply_busy(mut stream: UnixStream, realm: &str) {
    let response = BridgeResponse {
        protocol: BRIDGE_PROTOCOL,
        realm: realm.into(),
        result: Err(BridgeError::new(BridgeErrorCategory::Busy, "bridge request queue is full; retry")),
    };
    if let Err(error) = a2_server::bridge::write_frame(&mut stream, &response) {
        eprintln!("a2-server bridge: cannot reply to saturated client: {error}");
    }
}

impl Drop for BridgeSocket {
    fn drop(&mut self) {
        if let Err(error) = self.close() {
            eprintln!("a2-server bridge: shutdown failed: {error}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::os::unix::net::UnixStream;
    use std::sync::mpsc;

    fn socket_path() -> PathBuf {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.work/tmp/sdk-server/engine");
        fs::create_dir_all(&root).unwrap();
        root.canonicalize().unwrap().join(format!("bridge-socket-{}.sock", std::process::id()))
    }

    #[test]
    fn close_aborts_queued_incomplete_frames_and_removes_the_owned_socket() {
        let path = socket_path();
        let _ = fs::remove_file(&path);
        let mut bridge = BridgeSocket::bind(&path, "harbor").unwrap();
        let mut clients: Vec<UnixStream> = (0..8).map(|_| UnixStream::connect(&path).unwrap()).collect();
        let mut ids = Vec::new();
        for _ in &clients {
            ids.push(bridge.accepted.recv_timeout(Duration::from_secs(2)).unwrap());
        }
        let mut reading = Vec::new();
        for _ in 0..READERS {
            reading.push(bridge.reading.recv_timeout(Duration::from_secs(2)).unwrap());
        }
        assert!(reading.iter().all(|id| ids.contains(id)));
        let (send, receive) = mpsc::sync_channel(1);
        let close = thread::spawn(move || send.send(bridge.close()).unwrap());
        receive.recv_timeout(Duration::from_secs(1)).expect("close did not abort active reads").unwrap();
        close.join().unwrap();
        assert!(!path.exists());
        for client in &mut clients {
            let _ = client.write_all(&[0, 0, 0, 1, b'{']);
        }
    }
}
