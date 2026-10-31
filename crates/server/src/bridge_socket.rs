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
const WRITERS: usize = 4;
const REPLY_QUEUE: usize = MAX_BRIDGE_REQUESTS;
const REPLY_PRODUCER_RESERVATIONS: usize = 2;
const REPLY_CONSUMER_HANDOFFS: usize = WRITERS;
const REPLY_DISPATCH_CAPACITY: usize = REPLY_QUEUE + REPLY_PRODUCER_RESERVATIONS + REPLY_CONSUMER_HANDOFFS;
const ACTIVE_CONNECTION_CAPACITY: usize = MAX_BRIDGE_REQUESTS + REPLY_QUEUE + WRITERS + 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BridgeQueueMetrics {
    pub pending: usize,
    pub pending_peak: usize,
    pub active: usize,
    pub active_peak: usize,
    pub reply_dispatch_pending: usize,
    pub reply_dispatch_peak: usize,
    pub request_capacity: usize,
    pub reply_queue_capacity: usize,
    pub reply_producer_reservations: usize,
    pub reply_consumer_handoffs: usize,
    pub reply_dispatch_capacity: usize,
    pub active_capacity: usize,
}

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
    peak_pending: Arc<AtomicUsize>,
    peak_active: Arc<AtomicUsize>,
    reply_dispatch_pending: Arc<AtomicUsize>,
    reply_dispatch_peak: Arc<AtomicUsize>,
    active: Arc<Mutex<BTreeMap<u64, UnixStream>>>,
    listener: Option<JoinHandle<()>>,
    readers: Vec<JoinHandle<()>>,
    reply_sender: Option<mpsc::SyncSender<ReplyWork>>,
    writers: Vec<JoinHandle<()>>,
    received: Option<mpsc::Receiver<IncomingRequest>>,
    listener_errors: mpsc::Receiver<String>,
    #[cfg(test)]
    accepted: mpsc::Receiver<u64>,
    #[cfg(test)]
    reading: mpsc::Receiver<u64>,
}

struct ReplyWork {
    id: u64,
    stream: UnixStream,
    response: BridgeResponse,
    pending_counted: bool,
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
        let (reply_sender, reply_receiver) = mpsc::sync_channel::<ReplyWork>(REPLY_QUEUE);
        let reply_receiver = Arc::new(Mutex::new(reply_receiver));
        let (listener_error_sender, listener_errors) = mpsc::channel();
        let stopping = Arc::new(AtomicBool::new(false));
        let pending = Arc::new(AtomicUsize::new(0));
        let peak_pending = Arc::new(AtomicUsize::new(0));
        let peak_active = Arc::new(AtomicUsize::new(0));
        let reply_dispatch_pending = Arc::new(AtomicUsize::new(0));
        let reply_dispatch_peak = Arc::new(AtomicUsize::new(0));
        let active = Arc::new(Mutex::new(BTreeMap::new()));
        let mut writers = Vec::with_capacity(WRITERS);
        for _ in 0..WRITERS {
            let reply_receiver = Arc::clone(&reply_receiver);
            let active = Arc::clone(&active);
            let pending = Arc::clone(&pending);
            let reply_dispatch_pending = Arc::clone(&reply_dispatch_pending);
            let stopping = Arc::clone(&stopping);
            writers.push(thread::spawn(move || loop {
                let work = match reply_receiver.lock().expect("bridge reply queue is not poisoned").recv() {
                    Ok(work) => work,
                    Err(_) => return,
                };
                reply_dispatch_pending.fetch_sub(1, Ordering::AcqRel);
                let ReplyWork { id, mut stream, response, pending_counted } = work;
                if !stopping.load(Ordering::Acquire) {
                    if let Err(error) = a2_server::bridge::write_frame(&mut stream, &response) {
                        eprintln!("a2-server bridge: cannot reply to client: {error}");
                    }
                }
                if let Err(error) = finish_reply(&active, &pending, id, pending_counted) {
                    eprintln!("a2-server bridge: cannot complete client reply: {error}");
                }
            }));
        }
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
        let listener_peak_pending = Arc::clone(&peak_pending);
        let listener_peak_active = Arc::clone(&peak_active);
        let listener_reply_dispatch_pending = Arc::clone(&reply_dispatch_pending);
        let listener_reply_dispatch_peak = Arc::clone(&reply_dispatch_peak);
        let listener_active = Arc::clone(&active);
        let listener_reply_sender = reply_sender.clone();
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
                        if let Err(error) = stream.set_nonblocking(false).and_then(|()| stream.set_read_timeout(Some(timeout))).and_then(|()| stream.set_write_timeout(Some(timeout))) {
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
                        listener_peak_active.fetch_max(active.len(), Ordering::AcqRel);
                        drop(active);
                        let available = match listener_pending.try_update(Ordering::AcqRel, Ordering::Acquire, |current| (current < MAX_BRIDGE_REQUESTS).then_some(current + 1)) {
                            Ok(pending) => {
                                listener_peak_pending.fetch_max(pending + 1, Ordering::AcqRel);
                                true
                            }
                            Err(_) => false,
                        };
                        if !available {
                            reply_busy(&listener_reply_sender, &listener_reply_dispatch_pending, &listener_reply_dispatch_peak, &listener_active, &listener_pending, id, stream, &listener_realm, false);
                            continue;
                        }
                        match streams.try_send(QueuedStream { id, stream }) {
                            Ok(()) => {
                                if let Some(accepted) = &accepted_sender {
                                    let _ = accepted.send(id);
                                }
                            }
                            Err(mpsc::TrySendError::Full(queued)) => {
                                reply_busy(&listener_reply_sender, &listener_reply_dispatch_pending, &listener_reply_dispatch_peak, &listener_active, &listener_pending, id, queued.stream, &listener_realm, true);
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
            peak_pending,
            peak_active,
            reply_dispatch_pending,
            reply_dispatch_peak,
            active,
            listener: Some(listener),
            readers,
            reply_sender: Some(reply_sender),
            writers,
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

    pub fn queue_metrics(&self) -> BridgeQueueMetrics {
        BridgeQueueMetrics {
            pending: self.pending.load(Ordering::Acquire),
            pending_peak: self.peak_pending.load(Ordering::Acquire),
            active: self.active.lock().expect("bridge active stream map is not poisoned").len(),
            active_peak: self.peak_active.load(Ordering::Acquire),
            reply_dispatch_pending: self.reply_dispatch_pending.load(Ordering::Acquire),
            reply_dispatch_peak: self.reply_dispatch_peak.load(Ordering::Acquire),
            request_capacity: MAX_BRIDGE_REQUESTS,
            reply_queue_capacity: REPLY_QUEUE,
            reply_producer_reservations: REPLY_PRODUCER_RESERVATIONS,
            reply_consumer_handoffs: REPLY_CONSUMER_HANDOFFS,
            reply_dispatch_capacity: REPLY_DISPATCH_CAPACITY,
            active_capacity: ACTIVE_CONNECTION_CAPACITY,
        }
    }

    pub fn respond(&mut self, id: u64, stream: UnixStream, response: BridgeResponse) -> Result<(), String> {
        let sender = self.reply_sender.as_ref().ok_or("bridge reply queue is closed")?;
        let work = ReplyWork { id, stream, response, pending_counted: true };
        let reply_dispatch_pending = self.reply_dispatch_pending.fetch_add(1, Ordering::AcqRel) + 1;
        self.reply_dispatch_peak.fetch_max(reply_dispatch_pending, Ordering::AcqRel);
        match sender.try_send(work) {
            Ok(()) => Ok(()),
            Err(mpsc::TrySendError::Full(work)) => {
                self.reply_dispatch_pending.fetch_sub(1, Ordering::AcqRel);
                eprintln!("a2-server bridge: reply queue is full; closing client connection");
                finish_reply(&self.active, &self.pending, work.id, work.pending_counted)?;
                drop(work);
                Ok(())
            }
            Err(mpsc::TrySendError::Disconnected(work)) => {
                self.reply_dispatch_pending.fetch_sub(1, Ordering::AcqRel);
                finish_reply(&self.active, &self.pending, work.id, work.pending_counted)?;
                drop(work);
                Err("bridge reply workers stopped unexpectedly".into())
            }
        }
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
        self.reply_sender.take();
        for writer in self.writers.drain(..) {
            if writer.join().is_err() && failure.is_none() {
                failure = Some("bridge reply writer panicked".to_string());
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

fn reply_busy(
    sender: &mpsc::SyncSender<ReplyWork>,
    reply_dispatch_pending: &AtomicUsize,
    reply_dispatch_peak: &AtomicUsize,
    active: &Arc<Mutex<BTreeMap<u64, UnixStream>>>,
    pending: &Arc<AtomicUsize>,
    id: u64,
    stream: UnixStream,
    realm: &str,
    pending_counted: bool,
) {
    let response = BridgeResponse {
        protocol: BRIDGE_PROTOCOL,
        realm: realm.into(),
        result: Err(BridgeError::new(BridgeErrorCategory::Busy, "bridge request queue is full; retry")),
    };
    let work = ReplyWork { id, stream, response, pending_counted };
    let dispatch_pending = reply_dispatch_pending.fetch_add(1, Ordering::AcqRel) + 1;
    reply_dispatch_peak.fetch_max(dispatch_pending, Ordering::AcqRel);
    match sender.try_send(work) {
        Ok(()) => {}
        Err(mpsc::TrySendError::Full(work) | mpsc::TrySendError::Disconnected(work)) => {
            reply_dispatch_pending.fetch_sub(1, Ordering::AcqRel);
            if let Err(error) = finish_reply(active, pending, work.id, pending_counted) {
                eprintln!("a2-server bridge: cannot close saturated client: {error}");
            }
            drop(work);
        }
    }
}

fn finish_reply(active: &Mutex<BTreeMap<u64, UnixStream>>, pending: &AtomicUsize, id: u64, pending_counted: bool) -> Result<(), String> {
    let removed = active.lock().map_err(|_| "bridge active stream map is poisoned")?.remove(&id);
    if removed.is_none() {
        return Err("completed bridge request has no active connection".into());
    }
    if pending_counted {
        pending.try_update(Ordering::AcqRel, Ordering::Acquire, |current| current.checked_sub(1)).map_err(|_| "bridge pending request count underflowed")?;
    }
    Ok(())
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
    use std::time::Instant;

    static SOCKET_PATH_ID: AtomicU64 = AtomicU64::new(0);

    fn socket_path() -> PathBuf {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.work/tmp/sdk-server/service");
        fs::create_dir_all(&root).unwrap();
        let id = SOCKET_PATH_ID.fetch_add(1, Ordering::Relaxed);
        root.canonicalize().unwrap().join(format!("bridge-socket-{}-{id}.sock", std::process::id()))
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

    #[test]
    fn nonreading_large_response_does_not_block_another_client_or_shutdown() {
        let path = socket_path();
        let _ = fs::remove_file(&path);
        let mut bridge = BridgeSocket::bind(&path, "harbor").unwrap();
        let mut stalled = UnixStream::connect(&path).unwrap();
        stalled.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
        a2_server::bridge::write_request_frame(&mut stalled, &BridgeRequest {
            protocol: BRIDGE_PROTOCOL,
            realm: "harbor".into(),
            operation: a2_server::bridge::BridgeOperation::Profile { profile: "alice".into() },
        }).unwrap();
        let first = receive_request(&bridge);
        let mut controller = UnixStream::connect(&path).unwrap();
        controller.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
        a2_server::bridge::write_request_frame(&mut controller, &BridgeRequest {
            protocol: BRIDGE_PROTOCOL,
            realm: "harbor".into(),
            operation: a2_server::bridge::BridgeOperation::Profile { profile: "alice".into() },
        }).unwrap();
        let second = receive_request(&bridge);
        let large = BridgeResponse {
            protocol: BRIDGE_PROTOCOL,
            realm: "harbor".into(),
            result: Err(BridgeError::new(
                BridgeErrorCategory::Internal,
                "x".repeat(a2_server::bridge::MAX_BRIDGE_FRAME_BYTES - 1024),
            )),
        };
        let start = Instant::now();
        bridge.respond(first.id, first.stream, large).unwrap();
        assert!(start.elapsed() < Duration::from_millis(250));
        bridge.respond(second.id, second.stream, BridgeResponse {
            protocol: BRIDGE_PROTOCOL,
            realm: "harbor".into(),
            result: Err(BridgeError::new(BridgeErrorCategory::InvalidInput, "normal response")),
        }).unwrap();
        let normal = BridgeResponse::read_frame(&mut controller).unwrap();
        assert!(matches!(normal.result, Err(BridgeError { category: BridgeErrorCategory::InvalidInput, .. })));
        let deadline = Instant::now() + Duration::from_secs(2);
        while bridge.pending.load(Ordering::Acquire) != 1 && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(bridge.pending.load(Ordering::Acquire), 1);
        let start = Instant::now();
        bridge.close().unwrap();
        assert!(start.elapsed() < Duration::from_secs(1));
    }

    #[test]
    fn framed_responses_larger_than_a_socket_buffer_arrive_whole() {
        let path = socket_path();
        let _ = fs::remove_file(&path);
        let mut bridge = BridgeSocket::bind(&path, "harbor").unwrap();
        let mut client = UnixStream::connect(&path).unwrap();
        client.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        a2_server::bridge::write_request_frame(&mut client, &BridgeRequest {
            protocol: BRIDGE_PROTOCOL,
            realm: "harbor".into(),
            operation: a2_server::bridge::BridgeOperation::Profile { profile: "alice".into() },
        }).unwrap();
        let request = receive_request(&bridge);
        let payload = "x".repeat(64 * 1024);
        bridge.respond(request.id, request.stream, BridgeResponse {
            protocol: BRIDGE_PROTOCOL,
            realm: "harbor".into(),
            result: Err(BridgeError::new(BridgeErrorCategory::Internal, payload.clone())),
        }).unwrap();
        let response = BridgeResponse::read_frame(&mut client).unwrap();
        match response.result {
            Err(BridgeError { message, .. }) => assert_eq!(message, payload),
            Ok(_) => panic!("expected the framed error response"),
        }
        bridge.close().unwrap();
    }

    #[test]
    fn request_overload_returns_a_typed_busy_response() {
        let path = socket_path();
        let mut bridge = BridgeSocket::bind(&path, "harbor").unwrap();
        let mut clients = Vec::with_capacity(MAX_BRIDGE_REQUESTS);
        for _ in 0..MAX_BRIDGE_REQUESTS {
            let mut client = UnixStream::connect(&path).unwrap();
            client.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
            a2_server::bridge::write_request_frame(&mut client, &BridgeRequest {
                protocol: BRIDGE_PROTOCOL,
                realm: "harbor".into(),
                operation: a2_server::bridge::BridgeOperation::Profile { profile: "alice".into() },
            }).unwrap();
            clients.push(client);
        }
        for _ in 0..MAX_BRIDGE_REQUESTS {
            bridge.accepted.recv_timeout(Duration::from_secs(2)).unwrap();
        }
        assert_eq!(bridge.pending.load(Ordering::Acquire), MAX_BRIDGE_REQUESTS);
        let mut overloaded = UnixStream::connect(&path).unwrap();
        overloaded.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
        a2_server::bridge::write_request_frame(&mut overloaded, &BridgeRequest {
            protocol: BRIDGE_PROTOCOL,
            realm: "harbor".into(),
            operation: a2_server::bridge::BridgeOperation::Profile { profile: "alice".into() },
        }).unwrap();
        let response = BridgeResponse::read_frame(&mut overloaded).unwrap();
        assert!(matches!(response.result, Err(BridgeError { category: BridgeErrorCategory::Busy, .. })));
        assert_eq!(bridge.pending.load(Ordering::Acquire), MAX_BRIDGE_REQUESTS);
        bridge.close().unwrap();
        clients.clear();
    }

    fn receive_request(bridge: &BridgeSocket) -> IncomingRequest {
        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            if let Some(request) = bridge.try_receive().unwrap() {
                return request;
            }
            assert!(Instant::now() < deadline, "bridge did not receive the framed request");
            thread::sleep(Duration::from_millis(5));
        }
    }
}
