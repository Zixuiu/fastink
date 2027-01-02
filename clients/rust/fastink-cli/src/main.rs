mod mcp;

use std::io::Write;
use std::process::ExitCode;
use std::time::Instant;

use fastink_client::Client;

pub(crate) const VERSION: &str = env!("CARGO_PKG_VERSION");

const USAGE: &str = "\
fastink — render a URL to Markdown through a running fastink-engine

USAGE:
  fastink render <url> [options]     Render one URL, print Markdown
  fastink mcp [options]              Serve render(url) over MCP on stdio
  fastink --version | --help

OPTIONS:
  -e, --endpoint <url>   fastink-engine address (default http://127.0.0.1:8793,
                         or $FASTINK_ENDPOINT)
  -p, --policy <tier>    economy | stealth; must match the running service
      --seed <n>         identity seed hint forwarded as ?seed=<n>
      --json             Print the render metadata and Markdown as JSON
      --raw              Print the raw aria snapshot instead of Markdown
      --time             Print the wall clock time to stderr
  -h, --help             Show this help
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match dispatch(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("fastink: {error}");
            ExitCode::from(1)
        }
    }
}

fn dispatch(args: &[String]) -> Result<(), String> {
    let Some(command) = args.first().map(String::as_str) else {
        print!("{USAGE}");
        return Err("missing command".into());
    };
    if args.iter().skip(1).any(|arg| arg == "-h" || arg == "--help") {
        print!("{USAGE}");
        return Ok(());
    }
    match command {
        "-h" | "--help" | "help" => {
            print!("{USAGE}");
            Ok(())
        }
        "-V" | "--version" | "version" => {
            println!("fastink {VERSION}");
            Ok(())
        }
        "render" => render(&args[1..]),
        "mcp" => mcp::serve(&args[1..]),
        other => Err(format!("unknown command {other:?}\n\n{USAGE}")),
    }
}

struct Options {
    endpoint: Option<String>,
    policy: Option<String>,
    seed: Option<u64>,
    json: bool,
    raw: bool,
    time: bool,
    positional: Vec<String>,
}

fn parse_options(args: &[String]) -> Result<Options, String> {
    let mut options = Options {
        endpoint: None,
        policy: None,
        seed: None,
        json: false,
        raw: false,
        time: false,
        positional: Vec::new(),
    };
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        let mut value = |name: &str| -> Result<String, String> {
            iter.next()
                .cloned()
                .ok_or_else(|| format!("{name} needs a value"))
        };
        match arg.as_str() {
            "-e" | "--endpoint" => options.endpoint = Some(value("--endpoint")?),
            "-p" | "--policy" => options.policy = Some(value("--policy")?),
            "--seed" => {
                let raw = value("--seed")?;
                options.seed = Some(
                    raw.parse::<u64>()
                        .map_err(|_| format!("--seed expects an unsigned integer, got {raw:?}"))?,
                );
            }
            "--json" => options.json = true,
            "--raw" => options.raw = true,
            "--time" => options.time = true,
            "-h" | "--help" => {}
            other if other.starts_with('-') => return Err(format!("unknown option {other:?}")),
            other => options.positional.push(other.to_owned()),
        }
    }
    Ok(options)
}

fn client_from(options: &Options) -> Result<Client, String> {
    let endpoint = options
        .endpoint
        .clone()
        .or_else(|| std::env::var("FASTINK_ENDPOINT").ok());
    let mut client = match endpoint {
        Some(endpoint) => Client::new(&endpoint).map_err(|error| error.to_string())?,
        None => Client::from_env().map_err(|error| error.to_string())?,
    };
    if let Some(policy) = options.policy.as_deref() {
        client = client.with_policy(policy).map_err(|error| error.to_string())?;
    }
    if let Some(seed) = options.seed {
        client = client.with_seed(seed);
    }
    Ok(client)
}

fn render(args: &[String]) -> Result<(), String> {
    let options = parse_options(args)?;
    let url = options
        .positional
        .first()
        .ok_or_else(|| "render needs a URL, for example: fastink render https://example.com".to_owned())?;
    let client = client_from(&options)?;
    let started = Instant::now();
    let page = client.render(url).map_err(|error| error.to_string())?;
    let elapsed = started.elapsed();
    let mut stdout = std::io::stdout().lock();
    if options.json {
        let payload = serde_json::json!({
            "url": page.url,
            "markdown": page.markdown,
            "snapshot": page.snapshot,
            "backend_used": page.backend_used,
            "session_id": page.session_id,
            "identity_hash": page.identity_hash,
            "policy": page.policy,
            "challenge_detected": page.challenge_detected,
            "elapsed_ms": elapsed.as_secs_f64() * 1000.0,
        });
        writeln!(stdout, "{payload}").map_err(|error| error.to_string())?;
    } else if options.raw {
        writeln!(stdout, "{}", page.snapshot).map_err(|error| error.to_string())?;
    } else {
        writeln!(stdout, "{}", page.markdown).map_err(|error| error.to_string())?;
    }
    if options.time {
        eprintln!("fastink: {:.1} ms", elapsed.as_secs_f64() * 1000.0);
    }
    Ok(())
}
