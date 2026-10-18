use std::fs;
use std::io;
use std::os::unix::fs::{FileTypeExt, MetadataExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;
use a2_server::bridge::{BridgeError, BridgeErrorCategory, BridgeRequest, BridgeResponse, BRIDGE_DEADLINE_MILLIS, BRIDGE_PROTOCOL, MAX_BRIDGE_REQUESTS};

const READERS: usize = 4;

pub struct IncomingRequest {
    pub stream: UnixStream,
    pub request: Result<BridgeRequest, BridgeError>,
}

pub struct BridgeSocket {
    path: PathBuf,
    device: u64,
    inode: u64,
    stopping: Arc<AtomicBool>,
    pending: Arc<std::sync::atomic::AtomicUsize>,
    listener: Option<JoinHandle<()>>,
    readers: Vec<JoinHandle<()>>,
    received: Option<mpsc::Receiver<IncomingRequest>>,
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
                Err(error) if matches!(error.kind(), io::ErrorKind::ConnectionRefused | io::ErrorKind::NotFound) => fs::remove_file(path).map_err(|remove| format!("cannot remove stale bridge socket: {remove}"))?,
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
        let metadata = fs::symlink_metadata(path).map_err(|error| format!("cannot inspect bridge socket: {error}"))?;
        let (streams, stream_receiver) = mpsc::sync_channel::<UnixStream>(MAX_BRIDGE_REQUESTS);
        let stream_receiver = Arc::new(Mutex::new(stream_receiver));
        let (responses, received) = mpsc::sync_channel::<IncomingRequest>(MAX_BRIDGE_REQUESTS);
        let mut readers = Vec::with_capacity(READERS);
        for _ in 0..READERS {
            let stream_receiver = Arc::clone(&stream_receiver);
            let responses = responses.clone();
            readers.push(thread::spawn(move || loop {
                let stream = match stream_receiver.lock().expect("bridge stream queue is not poisoned").recv() {
                    Ok(stream) => stream,
                    Err(_) => return,
                };
                let mut stream = stream;
                let request = BridgeRequest::read_frame(&mut stream).map_err(|error| BridgeError::new(BridgeErrorCategory::InvalidInput, error.to_string()));
                if responses.send(IncomingRequest {stream, request}).is_err() {
                    return;
                }
            }));
        }
        drop(responses);
        let stopping = Arc::new(AtomicBool::new(false));
        let pending=Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let listener_stopping = Arc::clone(&stopping);
        let listener_pending=Arc::clone(&pending);
        let realm = realm.to_owned();
        let listener = thread::spawn(move || {
            while !listener_stopping.load(Ordering::Acquire) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        let timeout = Duration::from_millis(BRIDGE_DEADLINE_MILLIS);
                        if let Err(error) = stream.set_read_timeout(Some(timeout)).and_then(|()| stream.set_write_timeout(Some(timeout))) {
                            eprintln!("a2-server bridge: cannot set socket deadline: {error}");
                            continue;
                        }
                        let available=listener_pending.try_update(Ordering::AcqRel,Ordering::Acquire,|current|(current<MAX_BRIDGE_REQUESTS).then_some(current+1)).is_ok();
                        if !available {
                            let mut stream=stream;
                            {
                                let response = BridgeResponse {protocol:BRIDGE_PROTOCOL,realm:realm.clone(),result:Err(BridgeError::new(BridgeErrorCategory::Busy,"bridge request queue is full; retry"))};
                                if let Err(error) = a2_server::bridge::write_frame(&mut stream,&response) {eprintln!("a2-server bridge: cannot reply to saturated client: {error}");}
                            }
                            continue;
                        }
                        match streams.try_send(stream) {
                            Ok(()) => {}
                            Err(mpsc::TrySendError::Full(mut stream)) => {
                                listener_pending.fetch_sub(1,Ordering::AcqRel);
                                let response = BridgeResponse {protocol:BRIDGE_PROTOCOL,realm:realm.clone(),result:Err(BridgeError::new(BridgeErrorCategory::Busy,"bridge request queue is full; retry"))};
                                if let Err(error) = a2_server::bridge::write_frame(&mut stream,&response) {eprintln!("a2-server bridge: cannot reply to saturated client: {error}");}
                            }
                            Err(mpsc::TrySendError::Disconnected(_)) => {listener_pending.fetch_sub(1,Ordering::AcqRel);return;}
                        }
                    }
                    Err(error) if error.kind() == io::ErrorKind::WouldBlock => thread::sleep(Duration::from_millis(10)),
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                    Err(error) => {
                        eprintln!("a2-server bridge: listener stopped: {error}");
                        return;
                    }
                }
            }
        });
        Ok(Self {path:path.to_owned(),device:metadata.dev(),inode:metadata.ino(),stopping,pending,listener:Some(listener),readers,received:Some(received)})
    }

    pub fn try_receive(&self) -> Option<IncomingRequest> {
        self.received.as_ref()?.try_recv().ok()
    }

    pub fn complete(&self) {self.pending.fetch_sub(1,Ordering::AcqRel);}

    pub fn close(&mut self) {
        self.stopping.store(true,Ordering::Release);
        self.received.take();
        if let Some(listener) = self.listener.take() {let _ = listener.join();}
        for reader in self.readers.drain(..) {let _ = reader.join();}
        if let Ok(metadata) = fs::symlink_metadata(&self.path) {
            if metadata.file_type().is_socket() && metadata.dev()==self.device && metadata.ino()==self.inode {
                let _ = fs::remove_file(&self.path);
            }
        }
    }
}

impl Drop for BridgeSocket {
    fn drop(&mut self) {self.close();}
}
