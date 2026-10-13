use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

// The proxy admits one writer connection and suppresses the next armed COMMIT completion.
// Closing the child closes its request stream; shutdown then releases the response reader.
pub struct CommitProxy {
    pub url: String,
    armed: Arc<AtomicBool>,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<Result<(), String>>>,
}
impl CommitProxy {
    pub fn start(url: &str) -> Result<Self, String> {
        let config = a2_server::pg::Config::parse(url).map_err(|e|e.to_string())?;
        let listener = TcpListener::bind("127.0.0.1:0").map_err(|e|e.to_string())?;
        listener.set_nonblocking(true).map_err(|e|e.to_string())?;
        let port = listener.local_addr().map_err(|e|e.to_string())?.port();
        let proxy_url = format!("postgres://{}@127.0.0.1:{port}/{}",config.user,config.dbname.as_deref().unwrap_or(""));
        let armed = Arc::new(AtomicBool::new(false));
        let control = armed.clone();
        let stop = Arc::new(AtomicBool::new(false));
        let cancelled = stop.clone();
        let thread = std::thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(30);
            let mut caller = loop {
                match listener.accept() {
                    Ok((caller,_)) => break caller,
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        if cancelled.load(Ordering::SeqCst) { return Ok(()); }
                        if Instant::now() >= deadline { return Err("proxy accept timed out".into()); }
                        std::thread::sleep(Duration::from_millis(10));
                    },
                    Err(e) => return Err(e.to_string()),
                }
            };
            let mut backend = TcpStream::connect((config.host.as_str(),config.port)).map_err(|e|e.to_string())?;
            backend.set_read_timeout(Some(Duration::from_secs(30))).map_err(|e|e.to_string())?;
            backend.set_write_timeout(Some(Duration::from_secs(30))).map_err(|e|e.to_string())?;
            let mut request = caller.try_clone().map_err(|e|e.to_string())?;
            let mut upstream = backend.try_clone().map_err(|e|e.to_string())?;
            let sender = std::thread::spawn(move || {
                let outcome = std::io::copy(&mut request,&mut upstream);
                let _ = upstream.shutdown(Shutdown::Both);
                outcome
            });
            let result = (|| {
                loop {
                    let mut header = [0u8;5];
                    match backend.read_exact(&mut header) {
                        Ok(()) => {},
                        Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => return Ok(()),
                        Err(e) => return Err(e.to_string()),
                    }
                    let length = u32::from_be_bytes(header[1..].try_into().map_err(|_|"invalid proxy header")?);
                    if !(4..=16*1024*1024).contains(&length) { return Err("proxy frame exceeds bound".into()); }
                    let mut payload = vec![0u8;(length-4) as usize];
                    backend.read_exact(&mut payload).map_err(|e|e.to_string())?;
                    if header[0] == b'C' && payload == b"COMMIT\0" && control.load(Ordering::SeqCst) {
                        return Ok(());
                    }
                    caller.write_all(&header).and_then(|()|caller.write_all(&payload)).map_err(|e|e.to_string())?;
                }
            })();
            let _ = backend.shutdown(Shutdown::Both);
            let _ = caller.shutdown(Shutdown::Both);
            let send = sender.join().map_err(|_|"proxy request worker panicked")?;
            // A reset is expected when deliberately suppressing acknowledgement.
            if let Err(e) = send {
                if !control.load(Ordering::SeqCst) { return Err(e.to_string()); }
            }
            result
        });
        Ok(Self { url:proxy_url, armed, stop, thread:Some(thread) })
    }
    pub fn arm(&self) { self.armed.store(true,Ordering::SeqCst); }
    pub fn finish(mut self) -> Result<(),String> {
        self.stop.store(true,Ordering::SeqCst);
        self.thread.take().ok_or("proxy thread absent")?.join().map_err(|_|"proxy thread panicked")?
    }
}
impl Drop for CommitProxy {
    fn drop(&mut self) {
        self.stop.store(true,Ordering::SeqCst);
        if let Some(thread) = self.thread.take() {
            match thread.join() {
                Ok(Ok(())) => {},
                Ok(Err(e)) => eprintln!("proxy cleanup: {e}"),
                Err(_) => eprintln!("proxy cleanup thread panicked"),
            }
        }
    }
}
