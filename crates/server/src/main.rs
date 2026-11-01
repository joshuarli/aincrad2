use std::io::{self, BufRead, Write};
use std::path::Path;
use a2_base::ids::PlayerId;
use a2_base::SimTime;
use a2_runtime::SimInstant;
use a2_server::{RealmWriter, Store};
#[cfg(unix)]
mod bridge_socket;

fn main() {
    if let Err(error)=run() { eprintln!("a2-server: {error}");std::process::exit(1); }
}
fn run()->Result<(),String> {
    let args:Vec<String>=std::env::args().skip(1).collect();
    if args.len()<2 {return Err("usage: a2-server <migrate|init|claim|health|roster|scene|submit|receipt|events|writer|serve> DATABASE_URL [args]".into());}
    let mut store=Store::connect(&args[1])?;
    match args[0].as_str() {
        "migrate"=>store.migrate(),
        "init" if args.len()==5=>store.initialize(&args[2],Path::new(&args[3]),args[4].parse().map_err(|_|"seed must be u64")?),
        "claim" if args.len()==5=>print(&RealmWriter::take_over(store,&args[2])?.claim_profile(&args[3],PlayerId(args[4].parse().map_err(|_|"actor must be u32")?))?),
        "health" if args.len()==3=>print(&store.health(&args[2])?),
        "roster" if args.len()==3=>print(&store.roster(&args[2])?),
        "scene" if args.len()==3=>print(&store.scenes(&args[2])?),
        "drain" if args.len()==3=>RealmWriter::take_over(store,&args[2])?.drain(),
        "submit" if args.len()==6=>{
            let mut bytes=Vec::new();use std::io::Read;
            std::fs::File::open(&args[5]).map_err(|error|error.to_string())?.take((a2_server::MAX_COMMAND_BYTES+1) as u64).read_to_end(&mut bytes).map_err(|error|error.to_string())?;
            print(&store.submit(&args[2],&args[3],&args[4],&bytes)?)
        }
        "receipt" if args.len()==5=>print(&store.receipt(&args[2],&args[3],&args[4])?),
        "events" if args.len()==4=>print(&store.events(&args[2],&args[3],64)?),
        "events" if args.len()==6=>print(&store.events_since(&args[2],&args[3],args[4].parse().map_err(|_|"position must be decimal integer")?,args[5].parse().map_err(|_|"ordinal must be decimal integer")?,64)?),
        "serve" if args.len()==4=>serve(RealmWriter::take_over(store,&args[2])?,args[3].parse().map_err(|_|"maximum lag must be integer milliseconds")?,None,&args[2]),
        "serve" if args.len()==5=>serve(RealmWriter::take_over(store,&args[2])?,args[3].parse().map_err(|_|"maximum lag must be integer milliseconds")?,Some(Path::new(&args[4])),&args[2]),
        "writer" if args.len()==3=>{
            let mut writer=RealmWriter::take_over(store,&args[2])?;
            println!("{{\"ready\":true,\"epoch\":\"{}\"}}",writer.epoch());
            for line in io::stdin().lock().lines() {
                let line=line.map_err(|error|error.to_string())?;
                if line.len()>1024 {return Err("operator input too long".into());}
                let parts:Vec<_>=line.split_whitespace().collect();
                let result=match parts.as_slice() {
                    ["advance",minute]=>writer.advance(SimInstant::from(SimTime(minute.parse().map_err(|_|"minute must be u32")?))),
                    ["advance-millis",minute,millis]=>writer.advance(SimInstant::new(SimTime(minute.parse().map_err(|_|"minute must be u32")?),millis.parse().map_err(|_|"subminute must be u16")?)?),
                    ["grant",principal,actor]=>writer.control(principal,PlayerId(actor.parse().map_err(|_|"actor must be u32")?),true).and_then(|generation|print(&generation)),
                    ["revoke",principal,actor]=>writer.control(principal,PlayerId(actor.parse().map_err(|_|"actor must be u32")?),false).and_then(|generation|print(&generation)),
                    ["claim",profile,actor]=>writer.claim_profile(profile,PlayerId(actor.parse().map_err(|_|"actor must be u32")?)).and_then(|generation|print(&generation)),
                    ["checkpoint"]=>writer.checkpoint(),
                    ["publish"]=>{for publication in writer.publications()? {print(&publication)?;io::stdout().flush().map_err(|error|error.to_string())?;writer.acknowledge_publication(&publication)?;}Ok(())},
                    ["pause"]=>writer.pause(),
                    ["resume"]=>writer.resume(),
                    ["digest"]=>writer.digest().and_then(|digest|print(&a2_release::Digest::from(digest))),
                    ["drain"]=>{writer.drain()?;println!("{{\"drained\":true}}");return Ok(());}
                    _=>Err("operator commands: advance MINUTE, grant PRINCIPAL ACTOR, revoke PRINCIPAL ACTOR, claim PROFILE ACTOR, checkpoint, pause, resume, digest, drain".into()),
                };
                match result {Ok(())=>println!("{{\"ok\":true}}"),Err(error)=>{print(&serde_json::json!({"error":error}))?;return Err("writer stopped; reconnect to reconcile durable state".into());}}
            }
            writer.drain()
        }
        _=>Err("invalid command arguments".into()),
    }
}
fn print(value:&impl serde::Serialize)->Result<(),String> {println!("{}",serde_json::to_string(value).map_err(|error|error.to_string())?);Ok(())}

#[cfg(unix)]
fn serve(mut writer:RealmWriter,max_lag_ms:u64,socket_path:Option<&Path>,realm:&str)->Result<(),String> {
    use std::sync::mpsc::{sync_channel,RecvTimeoutError};
    use std::time::{Duration,Instant};
    const BRIDGE_REQUESTS_PER_ROUND: usize = 8;
    if max_lag_ms<100 {return Err("maximum lag must be at least 100 milliseconds".into());}
    let mut bridge=socket_path.map(|path|bridge_socket::BridgeSocket::bind(path,realm)).transpose()?;
    let (send,receive)=sync_channel::<Result<String,String>>(64);
    std::thread::spawn(move|| {
        let mut input=io::stdin().lock();
        loop {
            let mut bytes=Vec::new();use std::io::Read;
            let read=std::io::Read::by_ref(&mut input).take(1025).read_until(b'\n',&mut bytes);
            match read {
                Ok(0)=>break,
                Ok(_) if bytes.len()>1024=>{let _=send.send(Err("operator input exceeds 1024 bytes".into()));break;}
                Ok(_)=>{if send.send(String::from_utf8(bytes).map_err(|_|"operator input must be UTF-8".into())).is_err(){break;}}
                Err(error)=>{let _=send.send(Err(error.to_string()));break;}
            }
        }
    });
    let anchor=Instant::now();let initial=writer.now()?;let base=u64::from(initial.minute.0)*60_000+u64::from(initial.subminute_millis);let mut last=Instant::now();let mut operator_open=true;
    println!("{{\"ready\":true,\"epoch\":\"{}\"}}",writer.epoch());
    loop {
        let operation=if operator_open {receive.recv_timeout(Duration::from_millis(100))}else{std::thread::sleep(Duration::from_millis(100));Err(RecvTimeoutError::Timeout)};
        match operation {
            Ok(line)=>match line?.trim() {
                "drain"=>{writer.drain()?;if let Some(bridge)=&mut bridge {bridge.close()?;}return Ok(());}
                "checkpoint"=>writer.checkpoint()?,
                "pause"=>{writer.pause()?;if let Some(bridge)=&mut bridge {bridge.close()?;}return Ok(());}
                line if line.starts_with("claim ")=>{
                    let parts:Vec<_>=line.split_whitespace().collect();
                    if let ["claim",profile,actor]=parts.as_slice() {
                        let generation=writer.claim_profile(profile,PlayerId(actor.parse().map_err(|_|"actor must be u32")?))?;
                        print(&serde_json::json!({"claimed":true,"generation":generation}))?;
                    } else {return Err("operator command must be claim PROFILE ACTOR".into());}
                }
                _=>return Err("paced operator commands: drain, checkpoint, pause, claim PROFILE ACTOR".into()),
            },
            Err(RecvTimeoutError::Disconnected)=>{operator_open=false;}
            Err(RecvTimeoutError::Timeout)=>{},
        }
        if let Some(bridge)=&mut bridge {
            for _ in 0..BRIDGE_REQUESTS_PER_ROUND {
                let Some(incoming)=bridge.try_receive()? else {break};
                let response=match incoming.request {
                    Ok(request)=>writer.execute_bridge(request),
                    Err(error)=>a2_server::bridge::BridgeResponse {protocol:a2_server::bridge::BRIDGE_PROTOCOL,realm:realm.into(),result:Err(error)},
                };
                bridge.respond(incoming.id,incoming.stream,response)?;
            }
        }
        if last.elapsed()>Duration::from_millis(max_lag_ms) {writer.pause()?;if let Some(bridge)=&mut bridge {bridge.close()?;}return Err("realm paused: monotonic pacing lag exceeded configured limit".into());}
        let elapsed=u64::try_from(anchor.elapsed().as_millis()).map_err(|_|"monotonic clock overflow")?;
        let total=base.checked_add(elapsed).ok_or("pacing horizon overflow")?;
        let horizon=SimInstant::new(SimTime(u32::try_from(total/60_000).map_err(|_|"pacing minute overflow")?),u16::try_from(total%60_000).expect("fraction fits"))?;
        last=Instant::now();
        writer.advance(horizon)?;
        for publication in writer.publications()? {print(&publication)?;io::stdout().flush().map_err(|error|error.to_string())?;writer.acknowledge_publication(&publication)?;}
    }
}

#[cfg(not(unix))]
fn serve(_writer:RealmWriter,_max_lag_ms:u64,socket_path:Option<&Path>,_realm:&str)->Result<(),String> {
    if socket_path.is_some() {Err("Unix-domain writer RPC is supported on macOS and Linux".into())} else {Err("paced serving is supported on macOS and Linux".into())}
}
