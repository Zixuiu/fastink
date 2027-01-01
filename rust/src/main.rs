mod browser;
mod dispatch;
mod extract;
mod fixtures;
mod l0_cache;
mod l1_http;
mod l2_cfsolve;
mod platform;
mod recorder;
mod service;
mod session;
mod stats;
mod targets;
mod worker;

use std::error::Error;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use clap::{Parser, Subcommand, ValueEnum};
use tokio::net::TcpListener;
#[cfg(unix)]
use tokio::signal::unix::{signal, SignalKind};

use browser::{Browser, Config, Engine, WorkerKind};
use service::Service;
use session::{Backend, Policy, SessionManager};

const CHROMIUM_BASELINE: &str = include_str!("../../baseline.chromium.json");
const CAMOUFOX_BASELINE: &str = include_str!("../../baseline.camoufox.json");

#[derive(Clone, Copy, PartialEq, ValueEnum)]
enum Spoof {
    None,
    Camoufox,
}

#[derive(Subcommand)]
enum Action {
    /// Compare fixtures or a configured target with a browser reference.
    Record {
        /// Select one configured target by name.
        #[arg(long)]
        target: Option<String>,
    },
    /// Run the browser worker process over private stdio.
    Worker(WorkerArgs),
}

#[derive(clap::Args)]
struct WorkerArgs {
    #[arg(long)]
    fixture_port: u16,
    #[arg(long)]
    contexts: usize,
    #[arg(long)]
    idle_seconds: u64,
    #[arg(long)]
    rss_mib: u64,
    #[arg(long, default_value_t = 0)]
    restart_contexts: usize,
    #[arg(long, default_value_t = 0)]
    restart_seconds: u64,
    #[arg(long)]
    obscura_executable: Option<PathBuf>,
    #[arg(long)]
    camoufox_executable: Option<PathBuf>,
    #[arg(long)]
    chromium_executable: Option<PathBuf>,
    #[arg(long, default_value_t = 0)]
    worker_idle_seconds: u64,
    /// Backend mode this worker runs in: fast or stealth.
    #[arg(long)]
    mode: Option<String>,
}

#[derive(Parser)]
#[command(about = "Local single-session renderer: L0 cache in front of one fixed backend")]
struct Args {
    #[arg(long, default_value_t = 8792)]
    port: u16,
    /// Process-wide policy: economy = Obscura-Forged, stealth = Camoufox. Fixed
    /// for the whole process; requests cannot change it.
    #[arg(long, value_enum, default_value = "economy", global = true)]
    policy: Policy,
    #[arg(long, global = true)]
    obscura_executable: Option<PathBuf>,
    #[arg(long, global = true)]
    camoufox_executable: Option<PathBuf>,
    #[arg(long, global = true)]
    worker_script: Option<PathBuf>,
    /// Browser worker implementation: the Python script or the Rust worker.
    #[arg(long, value_enum, default_value_t = WorkerKind::Python, global = true)]
    worker: WorkerKind,
    /// Chromium executable used as the recording reference.
    #[arg(long, global = true)]
    chromium_executable: Option<PathBuf>,
    /// Start Obscura with its stealth feature enabled.
    #[arg(long, global = true)]
    obscura_stealth: bool,
    /// Inject the session identity into the page (spoof script).
    #[arg(long, value_enum, default_value = "none", global = true)]
    spoof: Spoof,
    /// L0 result cache TTL in seconds (default 5 minutes); 0 disables the L0 cache.
    #[arg(long, default_value_t = 300)]
    cache_ttl_seconds: u64,
    /// L0 result cache memory budget in MiB (oldest entries evicted past it).
    #[arg(long, default_value_t = 16)]
    cache_max_mib: u64,
    #[arg(long, default_value_t = 200)]
    thin_bytes: usize,
    #[arg(long, default_value_t = 120, global = true)]
    idle_seconds: u64,
    /// Main RSS recycle threshold and, when delegated, the main memory ceiling.
    #[arg(long, value_parser = clap::value_parser!(u64).range(1..=1_048_576), global = true)]
    rss_mib: Option<u64>,
    /// Concurrent Obscura worker slots; each reserves 80 MiB. Capped at
    /// startup by the cgroup v2 (or system) memory limit.
    #[arg(long, value_parser = clap::value_parser!(u64).range(1..=64), default_value_t = 4, global = true)]
    obscura_workers: u64,
    /// Concurrent Camoufox worker slots; each reserves 220 MiB. Capped at
    /// startup by the cgroup v2 (or system) memory limit.
    #[arg(long, value_parser = clap::value_parser!(u64).range(1..=64), default_value_t = 4, global = true)]
    camoufox_workers: u64,
    /// Restart the backend browser after this many closed contexts (0 disables).
    #[arg(long, default_value_t = 50, global = true)]
    restart_contexts: usize,
    /// Restart the backend browser after this many seconds (0 disables).
    #[arg(long, default_value_t = 600, global = true)]
    restart_seconds: u64,
    /// Session lifetime in seconds; the whole session (identity, proxy,
    /// context) is rebuilt when it expires.
    #[arg(long, default_value_t = 2400, global = true)]
    session_ttl_seconds: u64,
    /// Proxy URL for the session. May be repeated; new sessions rotate
    /// through the list.
    #[arg(long, global = true)]
    proxy_url: Vec<String>,
    /// JSON mapping of authorized target names to URLs and optional transforms.
    #[arg(long, global = true)]
    targets: Option<PathBuf>,
    /// Dedicated cgroup v2 leaf already containing the FastInk process.
    #[arg(long, global = true)]
    main_cgroup: Option<PathBuf>,
    /// Writable cgroup v2 parent for the Camoufox worker (stealth mode).
    #[arg(long, global = true)]
    cgroup_root: Option<PathBuf>,
    /// Camoufox worker RSS recycle threshold and, when delegated, its cgroup
    /// memory ceiling.
    #[arg(long, default_value_t = 1536, value_parser = clap::value_parser!(u64).range(1..=1_048_576), global = true)]
    backend_memory_mib: u64,
    /// Skip warming the backend browser when the HTTP service starts.
    #[arg(long, global = true)]
    no_prewarm: bool,
    /// cfsolve `challenge` binary used to solve challenges before rendering.
    #[arg(long, global = true)]
    cfsolve_bin: Option<PathBuf>,
    /// Directory or file with cfsolve browser profiles.
    #[arg(long, global = true)]
    cfsolve_profiles: Option<PathBuf>,
    #[arg(long, default_value_t = 45, global = true)]
    cfsolve_timeout_seconds: u64,
    #[arg(long, default_value_t = 1200, global = true)]
    cfsolve_clearance_ttl_seconds: u64,
    #[arg(long, default_value_t = 3, global = true)]
    cfsolve_unsolved_limit: u32,
    #[arg(long, default_value_t = 2, global = true)]
    cfsolve_concurrency: usize,
    #[command(subcommand)]
    action: Option<Action>,
}

#[tokio::main(flavor = "multi_thread", worker_threads = 2)]
async fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();
    if let Some(Action::Worker(worker_args)) = &args.action {
        return worker::run(worker::WorkerConfig {
            fixture_port: worker_args.fixture_port,
            contexts: worker_args.contexts,
            idle_seconds: worker_args.idle_seconds,
            rss_mib: worker_args.rss_mib,
            restart_contexts: worker_args.restart_contexts,
            restart_seconds: worker_args.restart_seconds,
            obscura_executable: worker_args.obscura_executable.clone(),
            camoufox_executable: worker_args.camoufox_executable.clone(),
            chromium_executable: worker_args.chromium_executable.clone(),
            obscura_stealth: args.obscura_stealth,
            spoof: (args.spoof == Spoof::Camoufox).then(|| "camoufox".to_string()),
            mode: worker_args.mode.clone(),
        })
        .await;
    }
    let backend = args.policy.backend();
    let rss_mib = args
        .rss_mib
        .unwrap_or(if cfg!(windows) { 512 } else { 256 });
    let obscura_executable = match (backend, args.obscura_executable) {
        (_, Some(path)) if executable(&path) => Some(path.canonicalize()?),
        (_, Some(_)) => return Err("--obscura-executable must point to an executable file".into()),
        (Backend::Obscura, None) => Some(
            find_obscura()
                .ok_or("mode fast requires Obscura in PATH or --obscura-executable")?,
        ),
        (Backend::Camoufox, None) => None,
    };
    let camoufox_executable = match (backend, args.camoufox_executable) {
        (_, Some(path)) if executable(&path) => Some(path.canonicalize()?),
        (_, Some(_)) => return Err("--camoufox-executable must point to an executable file".into()),
        (Backend::Camoufox, None) => Some(
            find_camoufox()
                .ok_or("mode stealth requires Camoufox in PATH or --camoufox-executable")?,
        ),
        (Backend::Obscura, None) => None,
    };
    let baseline = match backend {
        Backend::Obscura => CHROMIUM_BASELINE,
        Backend::Camoufox => CAMOUFOX_BASELINE,
    };
    let baseline = serde_json::from_str(baseline)?;
    if matches!(&args.action, Some(Action::Record { .. })) && args.worker == WorkerKind::Rust {
        return Err("--worker rust cannot record references; use the Python worker".into());
    }
    let worker_script = match args.worker_script {
        Some(path) => path.canonicalize()?,
        None => {
            let path = default_worker_path();
            if args.worker == WorkerKind::Python && !path.is_file() {
                return Err(format!(
                    "--worker python needs browser_worker.py next to the executable or --worker-script (missing {})",
                    path.display()
                )
                .into());
            }
            path
        }
    };
    let fixtures = Arc::new(fixtures::load()?);
    let site = TcpListener::bind(("127.0.0.1", 0)).await?;
    let fixture_port = site.local_addr()?.port();
    let targets = args
        .targets
        .as_deref()
        .map(targets::load)
        .transpose()?
        .unwrap_or_default();
    if targets.keys().any(|name| fixtures.contains_key(name)) {
        return Err("Configured target names cannot override built-in fixtures".into());
    }
    #[cfg(unix)]
    let cgroup = {
        let main_cgroup = args
            .main_cgroup
            .as_deref()
            .map(Path::canonicalize)
            .transpose()?;
        let parent = args.cgroup_root.or_else(|| {
            camoufox_executable.as_ref()?;
            main_cgroup.as_deref()?.parent().map(Path::to_path_buf)
        });
        match parent {
            Some(root) if camoufox_executable.is_some() => {
                let root = root.canonicalize()?;
                if let Some(main) = &main_cgroup {
                    if main.parent() != Some(root.as_path()) {
                        return Err("The worker cgroup parent must be the parent of --main-cgroup".into());
                    }
                }
                let limit = platform::Limit {
                    root,
                    bytes: args.backend_memory_mib * 1024 * 1024,
                };
                platform::Group::probe(&limit)
                    .await
                    .map_err(|error| format!("Cannot configure the worker cgroup: {error}"))?;
                Some(limit)
            }
            Some(_) => return Err("--cgroup-root requires a Camoufox backend".into()),
            None => None,
        }
    };
    #[cfg(unix)]
    if let Some(main) = args.main_cgroup.as_deref().map(Path::canonicalize).transpose()? {
        platform::configure_memory_cap(&main, rss_mib * 1024 * 1024)
            .map_err(|error| format!("Cannot configure the main cgroup: {error}"))?;
    }
    #[cfg(not(unix))]
    let cgroup = {
        if args.cgroup_root.is_some() || args.main_cgroup.is_some() {
            return Err("cgroup v2 options are only available on Linux".into());
        }
        camoufox_executable.as_ref().map(|_| platform::Limit {
            root: PathBuf::new(),
            bytes: args.backend_memory_mib * 1024 * 1024,
        })
    };
    let memory_bytes = platform::memory_limit_bytes();
    let obscura_slots = session::slot_limit(
        Backend::Obscura,
        Some(args.obscura_workers as usize),
        memory_bytes,
    );
    let camoufox_slots = session::slot_limit(
        Backend::Camoufox,
        Some(args.camoufox_workers as usize),
        memory_bytes,
    );
    let slots = match backend {
        Backend::Obscura => obscura_slots,
        Backend::Camoufox => camoufox_slots,
    };
    println!(
        "policy={} backend={} worker_slots={} obscura_workers={} camoufox_workers={} memory_limit_mib={} session_ttl_seconds={}",
        args.policy.as_str(),
        backend.as_str(),
        slots,
        obscura_slots,
        camoufox_slots,
        memory_bytes.map_or(0, |bytes| bytes / (1024 * 1024)),
        args.session_ttl_seconds
    );
    let base_config = Config {
        fixture_port,
        worker_script,
        contexts: slots,
        idle_seconds: args.idle_seconds,
        worker_idle_seconds: 0,
        rss_mib: if backend == Backend::Camoufox {
            args.backend_memory_mib
        } else {
            rss_mib
        },
        restart_contexts: args.restart_contexts,
        restart_seconds: args.restart_seconds,
        camoufox_executable: if backend == Backend::Camoufox {
            camoufox_executable.clone()
        } else {
            None
        },
        obscura_executable: if backend == Backend::Obscura {
            obscura_executable.clone()
        } else {
            None
        },
        reference: false,
        obscura_stealth: args.obscura_stealth,
        spoof: (args.spoof == Spoof::Camoufox).then(|| "camoufox".to_string()),
        cgroup,
        worker: args.worker,
        chromium_executable: args
            .chromium_executable
            .as_deref()
            .map(Path::canonicalize)
            .transpose()?,
        identity: None,
        proxy: None,
        worker_mode: args.policy.worker_mode().to_owned(),
    };
    let launches = base_config.clone();
    let sessions = SessionManager::new(
        args.policy,
        Duration::from_secs(args.session_ttl_seconds),
        args.proxy_url.clone(),
        Box::new(move |seed| {
            let config = Config {
                identity: Some(seed.identity.clone()),
                proxy: seed.proxy.clone(),
                ..launches.clone()
            };
            Ok(Arc::new(Browser::new(config)) as Arc<dyn Engine>)
        }),
    );
    let l2: Option<Arc<dyn l2_cfsolve::Solver>> = match (args.cfsolve_bin, args.cfsolve_profiles) {
        (Some(binary), Some(profiles)) => {
            if !executable(&binary) {
                return Err("--cfsolve-bin must point to an executable file".into());
            }
            let stage = l2_cfsolve::Stage::new(l2_cfsolve::Config {
                binary: binary.canonicalize()?,
                profiles: profiles.canonicalize()?,
                timeout: Duration::from_secs(args.cfsolve_timeout_seconds),
                clearance_ttl: Duration::from_secs(args.cfsolve_clearance_ttl_seconds),
                unsolved_limit: args.cfsolve_unsolved_limit,
                concurrency: args.cfsolve_concurrency,
            })
            .map_err(|error| format!("Cannot configure the challenge solver: {error}"))?;
            Some(Arc::new(stage))
        }
        (None, None) => None,
        _ => return Err("--cfsolve-bin and --cfsolve-profiles must be supplied together".into()),
    };
    let service = Arc::new(Service::new(
        sessions,
        Arc::clone(&fixtures),
        targets,
        l1_http::client()?,
        l2,
        service::Settings {
            origin: format!("http://127.0.0.1:{fixture_port}"),
            cache_ttl: Duration::from_secs(args.cache_ttl_seconds),
            cache_max_bytes: usize::try_from(args.cache_max_mib.saturating_mul(1024 * 1024))
                .unwrap_or(usize::MAX),
            baseline,
            thin_bytes: args.thin_bytes,
        },
    ));
    let fixture_router = Router::new().fallback(fixtures::serve).with_state(fixtures);
    let fixture_server = tokio::spawn(async move { axum::serve(site, fixture_router).await });
    let result = match args.action {
        Some(Action::Record { target: Some(name) }) => {
            if let Some(target) = service.targets.get(&name) {
                let chromium_reference = (backend == Backend::Obscura).then(|| {
                    Browser::new(Config {
                        obscura_executable: None,
                        camoufox_executable: None,
                        identity: None,
                        proxy: None,
                        ..base_config.clone()
                    })
                });
                let matched =
                    recorder::record_target(&service, &name, target, chromium_reference.as_ref())
                        .await;
                if let Some(reference) = chromium_reference {
                    reference.shutdown().await;
                }
                if matched {
                    Ok(())
                } else {
                    Err("Target recording differs from the browser reference".into())
                }
            } else {
                Err("Unknown configured target".into())
            }
        }
        Some(Action::Record { target: None }) => {
            let reference = Browser::new(Config {
                reference: true,
                obscura_executable: None,
                camoufox_executable: None,
                identity: None,
                proxy: None,
                ..base_config
            });
            let matched = recorder::compare(&service, &reference).await;
            reference.shutdown().await;
            if matched {
                Ok(())
            } else {
                Err("Replay differs from the reference".into())
            }
        }
        None => {
            if !args.no_prewarm {
                let warm = Arc::clone(&service);
                tokio::spawn(async move { warm.warmup().await; });
            }
            web_server(args.port, Arc::clone(&service)).await
        }
        Some(Action::Worker(_)) => Ok(()),
    };
    service.shutdown().await;
    fixture_server.abort();
    result
}

fn executable(path: &Path) -> bool {
    path.metadata().is_ok_and(|info| {
        info.is_file() && {
            #[cfg(unix)]
            {
                info.permissions().mode() & 0o111 != 0
            }
            #[cfg(not(unix))]
            {
                true
            }
        }
    })
}

fn find_in_path(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|directory| directory.join(name))
        .filter(|candidate| executable(candidate))
        .find_map(|candidate| candidate.canonicalize().ok())
}

fn find_obscura() -> Option<PathBuf> {
    find_in_path("obscura")
}

fn find_camoufox() -> Option<PathBuf> {
    find_in_path("camoufox")
}

fn default_worker_path() -> PathBuf {
    let sibling = std::env::current_exe()
        .ok()
        .map(|executable| executable.with_file_name("browser_worker.py"));
    if let Some(sibling) = &sibling {
        if sibling.is_file() {
            return sibling.clone();
        }
    }
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("browser_worker.py");
    source.canonicalize().unwrap_or(source)
}

async fn web_server(port: u16, service: Arc<Service>) -> Result<(), Box<dyn Error>> {
    #[cfg(unix)]
    let mut interrupt = signal(SignalKind::interrupt())?;
    #[cfg(unix)]
    let mut terminate = signal(SignalKind::terminate())?;
    let listener = TcpListener::bind(("127.0.0.1", port)).await?;
    service.sample_memory();
    let sampler = {
        let service = Arc::clone(&service);
        tokio::spawn(async move {
            let mut cadence = tokio::time::interval(Duration::from_millis(250));
            loop {
                cadence.tick().await;
                service.sample_memory();
            }
        })
    };
    println!("Serving local replay at http://{}", listener.local_addr()?);
    let api = Router::new().fallback(service::serve).with_state(service);
    let result = axum::serve(listener, api)
        .with_graceful_shutdown(async move {
            #[cfg(unix)]
            {
                tokio::select! {
                    _ = interrupt.recv() => {}
                    _ = terminate.recv() => {}
                }
            }
            #[cfg(not(unix))]
            {
                let _ = tokio::signal::ctrl_c().await;
            }
        })
        .await;
    sampler.abort();
    result.map_err(Into::into)
}
