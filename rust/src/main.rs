mod browser;
mod fixtures;
mod l0_cache;
mod l1_5_js;
mod l1_http;
mod l2_cfsolve;
mod l3_engine;
mod l4_camoufox;
mod recorder;
mod service;
mod stats;

use std::error::Error;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use clap::{Parser, Subcommand, ValueEnum};
use tokio::net::TcpListener;
use tokio::signal::unix::{signal, SignalKind};

use browser::{Browser, Config};
use service::Service;

const CHROMIUM_BASELINE: &str = include_str!("../../baseline.chromium.json");
const CAMOUFOX_BASELINE: &str = include_str!("../../baseline.camoufox.json");

#[derive(Clone, Copy, ValueEnum)]
enum Engine {
    Chromium,
    Camoufox,
}

#[derive(Subcommand)]
enum Action {
    /// Compare wrapper outputs with the original Python browser renderer.
    Record,
}

#[derive(Parser)]
#[command(about = "Local, layered replay service on Linux")]
struct Args {
    #[arg(long, default_value_t = 8792)]
    port: u16,
    #[arg(long, value_enum, default_value = "chromium", global = true)]
    engine: Engine,
    #[arg(long, global = true)]
    camoufox_executable: Option<PathBuf>,
    #[arg(long, global = true)]
    worker_script: Option<PathBuf>,
    #[arg(long, default_value_t = 30)]
    cache_ttl_seconds: u64,
    #[arg(long, default_value_t = 200)]
    thin_bytes: usize,
    #[arg(long, default_value_t = 120, global = true)]
    idle_seconds: u64,
    #[arg(long, default_value_t = 256, value_parser = clap::value_parser!(u64).range(1..), global = true)]
    rss_mib: u64,
    #[command(subcommand)]
    action: Option<Action>,
}

#[tokio::main(flavor = "multi_thread", worker_threads = 2)]
async fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();
    let camoufox_executable =
        match (args.engine, args.camoufox_executable) {
            (Engine::Camoufox, Some(path)) if path.is_file() => Some(path.canonicalize()?),
            (Engine::Chromium, None) => None,
            _ => return Err(
                "--engine camoufox requires --camoufox-executable pointing to an installed browser"
                    .into(),
            ),
        };
    let baseline = match args.engine {
        Engine::Chromium => CHROMIUM_BASELINE,
        Engine::Camoufox => CAMOUFOX_BASELINE,
    };
    let baseline = serde_json::from_str(baseline)?;
    let worker_script = match args.worker_script {
        Some(path) => path.canonicalize()?,
        None => default_worker_path()?,
    };
    let fixtures = Arc::new(fixtures::load()?);
    let site = TcpListener::bind(("127.0.0.1", 0)).await?;
    let fixture_port = site.local_addr()?.port();
    let context_limit = if camoufox_executable.is_some() { 2 } else { 4 };
    let cores = std::thread::available_parallelism()?.get();
    let config = Config {
        fixture_port,
        worker_script,
        camoufox_executable,
        contexts: context_limit.min(cores),
        idle_seconds: args.idle_seconds,
        rss_mib: args.rss_mib,
        reference: false,
    };
    let service = Arc::new(Service::new(
        Browser::new(config.clone()),
        Arc::clone(&fixtures),
        l1_http::client()?,
        format!("http://127.0.0.1:{fixture_port}"),
        Duration::from_secs(args.cache_ttl_seconds),
        baseline,
        args.thin_bytes,
    ));
    let fixture_router = Router::new().fallback(fixtures::serve).with_state(fixtures);
    let fixture_server = tokio::spawn(async move { axum::serve(site, fixture_router).await });

    let result = match args.action {
        Some(Action::Record) => {
            let reference = Browser::new(Config {
                reference: true,
                ..config
            });
            let matched = recorder::compare(&service, &reference).await;
            reference.shutdown().await;
            if matched {
                Ok(())
            } else {
                Err("Replay differs from the reference".into())
            }
        }
        None => web_server(args.port, Arc::clone(&service)).await,
    };
    service.browser.shutdown().await;
    fixture_server.abort();
    result
}

fn default_worker_path() -> std::io::Result<PathBuf> {
    let executable = std::env::current_exe()?;
    let sibling = executable.with_file_name("browser_worker.py");
    if sibling.is_file() {
        return Ok(sibling);
    }
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("browser_worker.py");
    source.canonicalize()
}

async fn web_server(port: u16, service: Arc<Service>) -> Result<(), Box<dyn Error>> {
    let mut interrupt = signal(SignalKind::interrupt())?;
    let mut terminate = signal(SignalKind::terminate())?;
    let listener = TcpListener::bind(("127.0.0.1", port)).await?;
    service.stats.sample_memory();
    let sampler = {
        let service = Arc::clone(&service);
        tokio::spawn(async move {
            let mut cadence = tokio::time::interval(Duration::from_millis(250));
            loop {
                cadence.tick().await;
                service.stats.sample_memory();
            }
        })
    };
    println!("Serving local replay at http://{}", listener.local_addr()?);
    let api = Router::new().fallback(service::serve).with_state(service);
    let result = axum::serve(listener, api)
        .with_graceful_shutdown(async move {
            tokio::select! {
                _ = interrupt.recv() => {}
                _ = terminate.recv() => {}
            }
        })
        .await;
    sampler.abort();
    result.map_err(Into::into)
}
