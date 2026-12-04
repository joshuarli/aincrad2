use std::io::{self, BufRead, Write};
use std::path::Path;
use a2_base::ids::PlayerId;
use a2_base::SimTime;
use a2_runtime::SimInstant;
use a2_server::{RealmWriter, Store};
#[cfg(unix)]
mod bridge_socket;

/// One command of the operator surface: the single declaration its help, its usage errors and its tests read.
struct Command {
    name: &'static str,
    /// The arguments after the command name, as the usage line shows them.
    usage: &'static str,
    /// The argument counts the command accepts, counting `DATABASE_URL`.
    counts: &'static [usize],
    summary: &'static str,
    example: &'static str,
}

const COMMANDS: &[Command] = &[
    Command { name: "migrate", usage: "DATABASE_URL", counts: &[1], summary: "Create or upgrade the database schema.", example: "a2-server migrate \"$A2_DATABASE_URL\"" },
    Command { name: "init", usage: "DATABASE_URL REALM RELEASE_DIR SEED", counts: &[4], summary: "Create a realm from an immutable release directory and a decimal u64 seed.", example: "a2-server init \"$A2_DATABASE_URL\" local dist/local.a2 1" },
    Command { name: "claim", usage: "DATABASE_URL REALM PROFILE ACTOR", counts: &[4], summary: "Take over the realm, bind PROFILE to the player ACTOR (a u32 id) and print the new generation.", example: "a2-server claim \"$A2_DATABASE_URL\" local alice 0" },
    Command { name: "health", usage: "DATABASE_URL REALM", counts: &[2], summary: "Print the realm's committed epoch, position, horizon, mode and queue depths as JSON.", example: "a2-server health \"$A2_DATABASE_URL\" local" },
    Command { name: "roster", usage: "DATABASE_URL REALM", counts: &[2], summary: "Print the realm's people and their activity as JSON.", example: "a2-server roster \"$A2_DATABASE_URL\" local" },
    Command { name: "scene", usage: "DATABASE_URL REALM", counts: &[2], summary: "Print the realm's scenes as JSON.", example: "a2-server scene \"$A2_DATABASE_URL\" local" },
    Command { name: "drain", usage: "DATABASE_URL REALM", counts: &[2], summary: "Take over the realm's writer from a stopped or running one, drain it and exit.", example: "a2-server drain \"$A2_DATABASE_URL\" local" },
    Command { name: "submit", usage: "DATABASE_URL REALM PRINCIPAL REQUEST_ID COMMAND_FILE", counts: &[5], summary: "Submit the JSON command in COMMAND_FILE (at most 65536 bytes) as one request and print its receipt.", example: "a2-server submit \"$A2_DATABASE_URL\" local alice request-1 command.json" },
    Command { name: "receipt", usage: "DATABASE_URL REALM PRINCIPAL REQUEST_ID", counts: &[4], summary: "Print the receipt of an earlier request as JSON.", example: "a2-server receipt \"$A2_DATABASE_URL\" local alice request-1" },
    Command { name: "events", usage: "DATABASE_URL REALM PRINCIPAL [POSITION ORDINAL]", counts: &[3, 5], summary: "Print up to 64 events for PRINCIPAL as JSON: the undelivered ones, or with POSITION and ORDINAL (decimal integers; -1 for the start of a position) those after that cursor.", example: "a2-server events \"$A2_DATABASE_URL\" local alice 0 -1" },
    Command { name: "writer", usage: "DATABASE_URL REALM", counts: &[2], summary: "Take over the writer and apply operator commands read from standard input (see Operator input); prints {\"ready\":true,\"epoch\":...} first.", example: "a2-server writer \"$A2_DATABASE_URL\" local" },
    Command { name: "serve", usage: "DATABASE_URL REALM MAX_LAG_MS [SOCKET_PATH]", counts: &[3, 4], summary: "Take over the writer and pace the realm against the wall clock, publishing as it goes; pauses if pacing lags past MAX_LAG_MS (at least 100). With SOCKET_PATH it also serves the gateway's Unix bridge there. Reads paced operator commands from standard input.", example: "a2-server serve \"$A2_DATABASE_URL\" local 5000 target/realm.sock" },
];

/// The help page, rendered from `COMMANDS`.
fn help() -> String {
    let mut text = String::from("Native fenced realm writer and durable PostgreSQL command ingress\n\nUsage: a2-server <COMMAND> DATABASE_URL [ARGUMENTS]\n\nCommands:\n");
    for command in COMMANDS {
        text.push_str(&format!("  {} {}\n      {}\n", command.name, command.usage, command.summary));
    }
    text.push_str("\nArguments:\n  DATABASE_URL  PostgreSQL connection string, as the first argument after the command (for example \"$A2_DATABASE_URL\")\n  REALM         Realm name; PRINCIPAL, PROFILE and REQUEST_ID are names the realm accepts as identities\n");
    text.push_str("\nOperator input (standard input of writer and serve; one command a line, at most 1024 bytes):\n  writer  advance MINUTE | advance-millis MINUTE MILLIS | grant PRINCIPAL ACTOR | revoke PRINCIPAL ACTOR | claim PROFILE ACTOR\n          | checkpoint | publish | pause | resume | digest | drain\n  serve   drain | checkpoint | pause | claim PROFILE ACTOR\n");
    text.push_str("\nOutput: data is JSON, one value a line, on standard output; diagnostics go to standard error.\nExit status: 0 on success, 1 on a runtime failure, 2 on a usage error.\n");
    text.push_str("\nOptions:\n  -h, --help  Print this help; works offline, without a database (also accepted after a command); a bare a2-server prints it too\n");
    text.push_str("\nExamples:\n");
    for command in COMMANDS {
        text.push_str(&format!("  {}\n", command.example));
    }
    text
}

/// A usage error found before any database is touched: an unknown command or option, or a wrong argument count.
fn check(args: &[String]) -> Result<(), String> {
    if let Some(option) = args.iter().find(|argument| argument.starts_with("--")) { return Err(format!("unknown option '{option}'")); }
    let Some(command) = COMMANDS.iter().find(|command| command.name == args[0]) else { return Err(format!("unknown command '{}'", args[0])); };
    let given = args.len() - 1;
    if command.counts.contains(&given) { return Ok(()); }
    Err(format!("{} takes {}; got {given} argument{}", command.name, command.usage, if given == 1 { "" } else { "s" }))
}

fn main() {
    let args:Vec<String>=std::env::args().skip(1).collect();
    if args.is_empty() || a2_help::wants_help(&args) { a2_help::print(&help()); return; }
    if let Err(message)=check(&args) { eprintln!("a2-server: {message}\n{}",a2_help::hint("a2-server")); std::process::exit(2); }
    if let Err(error)=run(&args) { eprintln!("a2-server: {error}");std::process::exit(1); }
}
fn run(args:&[String])->Result<(),String> {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn arguments(words: &[&str]) -> Vec<String> { words.iter().map(|word| (*word).to_owned()).collect() }

    #[test]
    fn every_command_has_a_distinct_name_and_examples_that_pass_the_usage_check() {
        let text = help();
        let shown = a2_help::contract::examples(&text, "a2-server");
        assert_eq!(shown.len(), COMMANDS.len());
        for (command, example) in COMMANDS.iter().zip(&shown) {
            assert_eq!(example[0], command.name);
            assert_eq!(check(example), Ok(()), "{example:?}");
            assert_eq!(a2_help::contract::undocumented_option(&text, example), None);
            assert_eq!(COMMANDS.iter().filter(|other| other.name == command.name).count(), 1);
            assert!(command.usage.split_whitespace().count() >= *command.counts.iter().max().unwrap_or(&0), "{} usage names every argument", command.name);
        }
        for entry in a2_help::contract::entries(&text) { assert!(COMMANDS.iter().any(|command| entry.path == [command.name])); }
        assert_eq!(a2_help::contract::entries(&text).len(), COMMANDS.len());
        assert!(a2_help::contract::undescribed(&text).is_empty());
    }

    #[test]
    fn a_usage_error_names_the_command_and_the_count_before_any_connection() {
        assert_eq!(check(&arguments(&["migrate", "postgres://x", "extra"])).unwrap_err(), "migrate takes DATABASE_URL; got 2 arguments");
        assert!(check(&arguments(&["events", "db", "realm", "alice", "0"])).unwrap_err().contains("events takes"));
        assert_eq!(check(&arguments(&["events", "db", "realm", "alice"])), Ok(()));
        assert_eq!(check(&arguments(&["events", "db", "realm", "alice", "0", "-1"])), Ok(()));
        assert_eq!(check(&arguments(&["serve", "db", "realm", "5000"])), Ok(()));
        assert_eq!(check(&arguments(&["frobnicate", "db"])).unwrap_err(), "unknown command 'frobnicate'");
        assert_eq!(check(&arguments(&["migrate", "--bogus"])).unwrap_err(), "unknown option '--bogus'");
    }
}
