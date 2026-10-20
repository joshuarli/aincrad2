use std::ffi::OsString;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    match arguments(std::env::args_os().skip(1)) {
        Ok((socket_path, listen)) => match smol::block_on(a2_gateway::serve(socket_path, listen)) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("a2-gateway: {error:?}");
                ExitCode::FAILURE
            }
        },
        Err(message) => {
            eprintln!("a2-gateway: {message}");
            ExitCode::from(2)
        }
    }
}

fn arguments(mut arguments: impl Iterator<Item = OsString>) -> Result<(PathBuf, SocketAddr), String> {
    let socket_path = arguments.next().map(PathBuf::from).ok_or_else(|| {
        "usage: a2-gateway SOCKET_PATH [LOOPBACK_ADDRESS]".to_owned()
    })?;
    let listen = match arguments.next() {
        Some(value) => value
            .to_str()
            .ok_or_else(|| "loopback address must be UTF-8".to_owned())?
            .parse::<SocketAddr>()
            .map_err(|error| format!("invalid loopback address: {error}"))?,
        None => "127.0.0.1:8080".parse().expect("default socket address is valid"),
    };
    if arguments.next().is_some() {
        return Err("usage: a2-gateway SOCKET_PATH [LOOPBACK_ADDRESS]".into());
    }
    if !listen.ip().is_loopback() {
        return Err("gateway bind address must be loopback".into());
    }
    Ok((socket_path, listen))
}
