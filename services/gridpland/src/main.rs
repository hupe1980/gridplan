//! `gridpland`: the service of gridplan.
#![forbid(unsafe_code)]

use clap::Parser;
use gridplan_core::RunOptions;
use gridplan_service::{Access, Token, ops, secret::secret, stopped};
use gridpland::{Planner, router};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

/// Keeps a folder of streets answered and shows which one breaks first.
#[allow(clippy::doc_markdown, reason = "shown in a terminal as it stands")]
#[derive(Parser)]
#[command(
    version,
    after_help = "Try it: `gridplan demo`, then `gridpland musterstrasse`.\nBehind a proxy, GRIDPLAN_TOKEN, or the file GRIDPLAN_TOKEN_FILE, holds the token every request has to carry."
)]
struct Args {
    /// The folder with the studies and their grids; reports are written into it
    folder: PathBuf,
    /// Where to listen; an address others can reach needs GRIDPLAN_TOKEN and --origin
    #[arg(long, default_value = "127.0.0.1:8090")]
    listen: SocketAddr,
    /// The address under which a proxy shows the desk, such as https://plan.example
    #[arg(long)]
    origin: Option<String>,
    /// Where to answer /livez, /readyz and /metrics, such as 127.0.0.1:9464 [default: nowhere]
    #[arg(long)]
    ops: Option<SocketAddr>,
    /// Save no studies; the folder then changes only from outside
    #[arg(long)]
    read_only: bool,
    /// Worker threads; no effect on the answers [default: all cores]
    #[arg(long)]
    threads: Option<usize>,
}

#[tokio::main]
async fn main() -> ExitCode {
    match serve(Args::parse()).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("gridpland: {message}");
            ExitCode::FAILURE
        }
    }
}

async fn serve(args: Args) -> Result<(), String> {
    if !args.folder.is_dir() {
        return Err(format!("{}: no such folder", args.folder.display()));
    }
    let token = secret("GRIDPLAN_TOKEN")?.map(|token| Token::new(&token));
    let origin = args.origin.as_deref();
    let guard = |at, token| {
        Access::new(at, origin, token).map_err(|e| format!("{e}; see GRIDPLAN_TOKEN and --origin"))
    };
    // Refused before the port is open.
    guard(args.listen, token.clone())?;
    let listener = listen(args.listen).await?;
    let at = listener.local_addr().map_err(|e| e.to_string())?;
    let access = guard(at, token)?;
    let options = RunOptions { threads: args.threads, ..RunOptions::default() };
    let source = origin.unwrap_or("urn:gridplan:local");
    let planner = Arc::new(Planner::new(args.folder, source, args.read_only, options)?);
    if let Some(address) = args.ops {
        let (listener, health) = (listen(address).await?, planner.clone());
        let routes = ops::router("gridplan", env!("CARGO_PKG_VERSION"), move || health.health());
        tokio::spawn(async move { axum::serve(listener, routes).await });
    }
    let worker = planner.clone();
    std::thread::spawn(move || worker.work());
    println!("The desk is at {}", args.origin.unwrap_or_else(|| format!("http://{at}")));
    let serving = axum::serve(listener, access.guard(router(planner))).with_graceful_shutdown(stopped());
    serving.await.map_err(|e| e.to_string())
}

async fn listen(address: SocketAddr) -> Result<tokio::net::TcpListener, String> {
    tokio::net::TcpListener::bind(address).await.map_err(|e| format!("{address}: {e}"))
}
