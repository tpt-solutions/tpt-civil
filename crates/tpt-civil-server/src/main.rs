//! Runs the asset-model web page and API on a local address.
//!
//! Usage: `civil-server [--addr 127.0.0.1:8080]`. Defaults to loopback; there is no login, so
//! do not bind to a public address.

use std::net::TcpListener;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut addr = String::from("127.0.0.1:8080");
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--addr" => match args.next() {
                Some(v) => addr = v,
                None => {
                    eprintln!("--addr needs a value, e.g. --addr 127.0.0.1:8080");
                    return ExitCode::from(2);
                }
            },
            "-h" | "--help" => {
                println!("civil-server [--addr HOST:PORT]  (default 127.0.0.1:8080)");
                return ExitCode::SUCCESS;
            }
            other => {
                eprintln!("unknown argument '{other}'; see --help");
                return ExitCode::from(2);
            }
        }
    }
    let listener = match TcpListener::bind(&addr) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("cannot bind {addr}: {e}");
            return ExitCode::FAILURE;
        }
    };
    match listener.local_addr() {
        Ok(a) => {
            println!("civil-server listening on http://{a}");
            if !a.ip().is_loopback() {
                eprintln!(
                    "warning: listening on a non-loopback address with no login; anyone who can reach it can run the models"
                );
            }
        }
        Err(_) => println!("civil-server listening on {addr}"),
    }
    match tpt_civil_server::serve(listener) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("server stopped: {e}");
            ExitCode::FAILURE
        }
    }
}
