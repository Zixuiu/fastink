mod browser;
mod fallback;
mod fixtures;
mod l0_cache;
mod l1_5_js;
mod l1_http;
mod l2_cfsolve;
mod platform;
mod recorder;
mod service;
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

use browser::{Browser, Config, WorkerKind};
use service::Service;

const CHROMIUM_BASELINE: &str = include_str!("../../baseline.chromium.json");
const CAMOUFOX_BASELINE: &str = include_str!("../../baseline.camoufox.json");

#[derive(Clone, Copy, ValueEnum)]
enum Engine {
    Obscura,
    Chromium,
    Camoufox,
}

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
}

#[derive(Parser)]
#[command(about = "Local, layered replay service on Linux")]
struct Args {
    #[arg(long, default_value_t = 8792)]
    port: u16,
    /// Default is Obscura when installed, otherwise Chromium.
    #[arg(long, value_enum, global = true)]
    engine: Option<Engine>,
    #[arg(long, global = true)]
    obscura_executable: Option<PathBuf>,
    #[arg(long, global = true)]
    camoufox_executable: Option<PathBuf>,
    /// Enable the L4 Camoufox fallback tier (off by default; Camoufox is deprecated).
    #[arg(long, global = true)]
    enable_l4: bool,
    #[arg(long, global = true)]
    worker_script: Option<PathBuf>,
    /// Browser worker implementation: the Python script or the Rust worker.
    #[arg(long, value_enum, default_value_t = WorkerKind::Python, global = true)]
    worker: WorkerKind,
    /// Chromium executable for the Rust worker when Obscura is not used.
    #[arg(long, global = true)]
    chromium_executable: Option<PathBuf>,
    /// Start the L3 Obscura server with its stealth feature enabled.
    #[arg(long, global = true)]
    obscura_stealth: bool,
    /// Per-context fingerprint spoofing for the L3 engine.
    #[arg(long, value_enum, default_value = "none", global = true)]
    spoof: Spoof,
    /// L0 result cache TTL in seconds; 0 disables the L0 cache.
    #[arg(long, default_value_t = 30)]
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
    /// Override the L3 context limit (default: CPU cores, capped at 4).
    #[arg(long, value_parser = clap::value_parser!(u64).range(1..=64), global = true)]
    l3_contexts: Option<u64>,
    /// Restart the L3 browser process after this many closed contexts (0 disables).
    #[arg(long, default_value_t = 50, global = true)]
    l3_restart_contexts: usize,
    /// Restart the L3 browser process after this many seconds (0 disables).
    #[arg(long, default_value_t = 600, global = true)]
    l3_restart_seconds: u64,
    /// JSON mapping of authorized target names to URLs and optional transforms.
    #[arg(long, global = true)]
    targets: Option<PathBuf>,
    /// Dedicated cgroup v2 leaf already containing the FastInk process.
    #[arg(long, global = true)]
    main_cgroup: Option<PathBuf>,
    /// Writable cgroup v2 parent with its memory controller enabled.
    #[arg(long, global = true)]
    l4_cgroup_root: Option<PathBuf>,
    /// L4 RSS recycle threshold and, when delegated, its cgroup memory ceiling.
    #[arg(long, default_value_t = 1536, value_parser = clap::value_parser!(u64).range(1..=1_048_576), global = true)]
    l4_memory_mib: u64,
    /// Restart the L4 browser process after this many closed contexts (0 disables).
    #[arg(long, default_value_t = 20, global = true)]
    l4_restart_contexts: usize,
    /// Restart the L4 browser process after this many seconds (0 disables).
    #[arg(long, default_value_t = 300, global = true)]
    l4_restart_seconds: u64,
    /// Skip warming the L3 and L4 browsers when the HTTP service starts.
    #[arg(long, global = true)]
    no_prewarm: bool,
    /// cfsolve `challenge` binary used by L2.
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
        })
        .await;
    }
    let rss_mib = args
        .rss_mib
        .unwrap_or(if cfg!(windows) { 512 } else { 256 });
    let obscura_executable = match (args.engine, args.obscura_executable) {
        (Some(Engine::Chromium), Some(_)) => {
            return Err("--engine chromium and --obscura-executable are mutually exclusive".into());
        }
        (Some(Engine::Chromium), None) => None,
        (_, Some(path)) if executable(&path) => Some(path.canonicalize()?),
        (_, Some(_)) => return Err("--obscura-executable must point to an executable file".into()),
        (_, None) => find_obscura(),
    };
    let engine = args.engine.unwrap_or_else(|| {
        if obscura_executable.is_some() {
            Engine::Obscura
        } else {
            Engine::Chromium
        }
    });
    if matches!(engine, Engine::Obscura) && obscura_executable.is_none() {
        return Err("--engine obscura requires Obscura in PATH or --obscura-executable".into());
    }
    let l4_enabled = matches!(engine, Engine::Camoufox) || args.enable_l4;
    let camoufox_executable = match (l4_enabled, args.camoufox_executable) {
        (false, Some(_)) => {
            eprintln!("L4 is disabled by default; ignoring --camoufox-executable (pass --enable-l4 to enable L4)");
            None
        }
        (false, None) => None,
        (true, Some(path)) if executable(&path) => Some(path.canonicalize()?),
        (true, _) => {
            return Err("--enable-l4 requires --camoufox-executable pointing to an installed browser".into())
        }
    };
    let baseline = match engine {
        Engine::Obscura | Engine::Chromium => CHROMIUM_BASELINE,
        Engine::Camoufox => CAMOUFOX_BASELINE,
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
        let l4_parent = args.l4_cgroup_root.or_else(|| {
            camoufox_executable.as_ref()?;
            main_cgroup.as_deref()?.parent().map(Path::to_path_buf)
        });
        match l4_parent {
            Some(root) if camoufox_executable.is_some() => {
                let root = root.canonicalize()?;
                if let Some(main) = &main_cgroup {
                    if main.parent() != Some(root.as_path()) {
                        return Err("The L4 cgroup parent must be the parent of --main-cgroup".into());
                    }
                }
                let limit = platform::Limit {
                    root,
                    bytes: args.l4_memory_mib * 1024 * 1024,
                };
                platform::Group::probe(&limit)
                    .await
                    .map_err(|error| format!("Cannot configure the L4 cgroup: {error}"))?;
                Some(limit)
            }
            Some(_) => return Err("--l4-cgroup-root requires --camoufox-executable".into()),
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
        if args.l4_cgroup_root.is_some() || args.main_cgroup.is_some() {
            return Err("cgroup v2 options are only available on Linux".into());
        }
        camoufox_executable.as_ref().map(|_| platform::Limit {
            root: PathBuf::new(),
            bytes: args.l4_memory_mib * 1024 * 1024,
        })
    };
    let cores = std::thread::available_parallelism()?.get();
    let l3_config = Config {
        fixture_port,
        worker_script,
        contexts: args
            .l3_contexts
            .map_or_else(|| platform::context_limit(cores), |limit| limit as usize),
        idle_seconds: args.idle_seconds,
        worker_idle_seconds: 0,
        rss_mib,
        restart_contexts: args.l3_restart_contexts,
        restart_seconds: args.l3_restart_seconds,
        camoufox_executable: None,
        obscura_executable,
        reference: false,
        obscura_stealth: args.obscura_stealth,
        spoof: (args.spoof == Spoof::Camoufox).then(|| "camoufox".to_string()),
        cgroup: None,
        worker: args.worker,
        chromium_executable: args
            .chromium_executable
            .as_deref()
            .map(Path::canonicalize)
            .transpose()?,
    };
    let mut l4_config = camoufox_executable.map(|path| Config {
        contexts: cores.min(2),
        worker_idle_seconds: 60,
        rss_mib: args.l4_memory_mib,
        restart_contexts: args.l4_restart_contexts,
        restart_seconds: args.l4_restart_seconds,
        camoufox_executable: Some(path),
        obscura_executable: None,
        spoof: None,
        cgroup,
        ..l3_config.clone()
    });
    let (config, secondary_l3) = match engine {
        Engine::Camoufox => {
            let fixture_config = l4_config.take().expect("validated Camoufox executable");
            let authorized_l3 = (!targets.is_empty()).then(|| Browser::new(l3_config.clone()));
            (fixture_config, authorized_l3)
        }
        Engine::Obscura | Engine::Chromium => (l3_config.clone(), None),
    };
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
            .map_err(|error| format!("Cannot configure L2 cfsolve: {error}"))?;
            Some(Arc::new(stage))
        }
        (None, None) => None,
        _ => return Err("--cfsolve-bin and --cfsolve-profiles must be supplied together".into()),
    };
    let service = Arc::new(Service::new(
        Arc::new(Browser::new(config.clone())) as Arc<dyn browser::Engine>,
        secondary_l3.map(|browser| Arc::new(browser) as Arc<dyn browser::Engine>),
        l4_config.map(|config| Arc::new(Browser::new(config)) as Arc<dyn browser::Engine>),
        Arc::clone(&fixtures),
        targets,
        l1_http::client()?,
        l2,
        service::Settings {
            origin: format!("http://127.0.0.1:{fixture_port}"),
            cache_ttl: Duration::from_secs(args.cache_ttl_seconds),
            cache_max_bytes: usize::try_from(args.cache_max_mib.saturating_mul(1024 * 1024)).unwrap_or(usize::MAX),
            baseline,
            thin_bytes: args.thin_bytes,
        },
    ));
    let fixture_router = Router::new().fallback(fixtures::serve).with_state(fixtures);
    let fixture_server = tokio::spawn(async move { axum::serve(site, fixture_router).await });
    let result = match args.action {
        Some(Action::Record { target: Some(name) }) => {
            if let Some(target) = service.targets.get(&name) {
                let chromium_reference = service.l3().obscura().then(|| {
                    Browser::new(Config {
                        obscura_executable: None,
                        ..l3_config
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

fn find_obscura() -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|directory| directory.join("obscura"))
        .filter(|candidate| executable(candidate))
        .find_map(|candidate| candidate.canonicalize().ok())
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
