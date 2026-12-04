use std::ffi::OsString;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "usage: a2-gateway SOCKET_PATH [LOOPBACK_ADDRESS]";

const HELP: &str = "Loopback HTTP gateway for local realm profiles

Usage: a2-gateway SOCKET_PATH [LOOPBACK_ADDRESS]

Serves the realm writer's Unix bridge over HTTP on a loopback address until it is stopped by a
signal. Start the writer first: `a2-server serve DATABASE_URL REALM MAX_LAG_MS SOCKET_PATH`.
Without arguments it prints this help and exits; it serves only when given a socket path.

Arguments:
  SOCKET_PATH       Unix-domain socket of the running a2-server writer (required)
  LOOPBACK_ADDRESS  Address and port to listen on; a non-loopback address is refused [default: 127.0.0.1:8080]

Options:
  -h, --help  Print this help (also accepted after an argument); a bare a2-gateway prints it too
  --          End of options; what follows is a socket path or address

Exit status:
  0 after help or a clean stop, 1 when serving fails, 2 on a usage error.

Examples:
  a2-gateway target/realm.sock
  a2-gateway target/realm.sock 127.0.0.1:8081
";

enum Parsed {
    Help,
    Serve(PathBuf, SocketAddr),
}

fn main() -> ExitCode {
    match arguments(std::env::args_os().skip(1)) {
        Ok(Parsed::Help) => {
            a2_help::print(HELP);
            ExitCode::SUCCESS
        }
        Ok(Parsed::Serve(socket_path, listen)) => match smol::block_on(a2_gateway::serve(socket_path, listen)) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("a2-gateway: {error:?}");
                ExitCode::FAILURE
            }
        },
        Err(message) => {
            eprintln!("a2-gateway: {message}\n{}", a2_help::hint("a2-gateway"));
            ExitCode::from(2)
        }
    }
}

fn arguments(arguments: impl Iterator<Item = OsString>) -> Result<Parsed, String> {
    let mut positionals = Vec::new();
    let mut options_end = false;
    for argument in arguments {
        if !options_end {
            match argument.to_str() {
                Some("-h" | "--help") => return Ok(Parsed::Help),
                Some("--") => { options_end = true; continue; }
                Some(option) if option.starts_with('-') && option.len() > 1 => return Err(format!("unknown option '{option}'")),
                _ => {}
            }
        }
        positionals.push(argument);
    }
    if let Some(extra) = positionals.get(2) { return Err(format!("unexpected argument '{}'; {USAGE}", extra.to_string_lossy())); }
    let mut positionals = positionals.into_iter();
    let Some(socket_path) = positionals.next().map(PathBuf::from) else { return Ok(Parsed::Help) };
    let listen = match positionals.next() {
        Some(value) => value
            .to_str()
            .ok_or_else(|| "loopback address must be UTF-8".to_owned())?
            .parse::<SocketAddr>()
            .map_err(|error| format!("invalid loopback address: {error}"))?,
        None => "127.0.0.1:8080".parse().expect("default socket address is valid"),
    };
    if !listen.ip().is_loopback() {
        return Err("gateway bind address must be loopback".into());
    }
    Ok(Parsed::Serve(socket_path, listen))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(args: &[&str]) -> Result<Parsed, String> { arguments(args.iter().map(OsString::from)) }

    #[test]
    fn every_documented_example_parses() {
        let shown = a2_help::contract::examples(HELP, "a2-gateway");
        assert_eq!(shown.len(), 2);
        for example in &shown {
            let args: Vec<&str> = example.iter().map(String::as_str).collect();
            assert!(matches!(parsed(&args), Ok(Parsed::Serve(..))), "{args:?}");
            assert_eq!(a2_help::contract::undocumented_option(HELP, example), None);
        }
    }

    #[test]
    fn the_socket_and_the_default_address_are_taken_as_given() {
        let Ok(Parsed::Serve(path, listen)) = parsed(&["run/realm.sock"]) else { panic!("did not serve") };
        assert_eq!((path, listen), (PathBuf::from("run/realm.sock"), "127.0.0.1:8080".parse().unwrap()));
        let Ok(Parsed::Serve(_, listen)) = parsed(&["run/realm.sock", "[::1]:9000"]) else { panic!("did not serve") };
        assert_eq!(listen, "[::1]:9000".parse().unwrap());
        let Ok(Parsed::Serve(path, _)) = parsed(&["--", "-odd.sock"]) else { panic!("did not serve") };
        assert_eq!(path, PathBuf::from("-odd.sock"));
    }

    #[test]
    fn help_is_asked_for_bare_or_with_either_flag_anywhere() {
        assert!(matches!(parsed(&[]), Ok(Parsed::Help)));
        assert!(matches!(parsed(&["-h"]), Ok(Parsed::Help)));
        assert!(matches!(parsed(&["run/realm.sock", "--help"]), Ok(Parsed::Help)));
    }

    #[test]
    fn mistakes_are_usage_errors_that_name_the_argument() {
        assert!(parsed(&["--bogus"]).err().is_some_and(|error| error.contains("--bogus")));
        assert!(parsed(&["s", "127.0.0.1:1", "extra"]).err().is_some_and(|error| error.contains("unexpected argument 'extra'") && error.contains("usage:")));
        assert!(parsed(&["s", "0.0.0.0:80"]).err().is_some_and(|error| error.contains("loopback")));
        assert!(parsed(&["s", "nonsense"]).err().is_some_and(|error| error.contains("invalid loopback address")));
    }
}
