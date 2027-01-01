use std::io::Write;

use device_profile::DeviceProfile;

fn usage() -> ! {
    eprintln!(
        "usage: device-profile --seed <u64> [--os windows|macos|linux] [--format native|compat] [--pretty]\n\
         Prints one coherent device profile as JSON."
    );
    std::process::exit(2);
}

fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let mut seed: Option<u64> = None;
    let mut os: Option<String> = None;
    let mut format = "native".to_string();
    let mut pretty = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--seed" => {
                i += 1;
                let Some(value) = args.get(i) else { usage() };
                seed = Some(value.parse::<u64>().unwrap_or_else(|_| usage()));
            }
            "--os" => {
                i += 1;
                os = args.get(i).cloned();
                if os.is_none() {
                    usage();
                }
            }
            "--format" => {
                i += 1;
                format = args.get(i).cloned().unwrap_or_else(|| usage());
            }
            "--pretty" => pretty = true,
            "-h" | "--help" => usage(),
            other => {
                eprintln!("unknown argument {other}");
                usage();
            }
        }
        i += 1;
    }
    let Some(seed) = seed else { usage() };
    let profile = match DeviceProfile::from_seed(seed, os.as_deref()) {
        Ok(profile) => profile,
        Err(err) => {
            eprintln!("device-profile: {err}");
            std::process::exit(1);
        }
    };
    let payload = match format.as_str() {
        "native" => {
            if pretty {
                profile.to_pretty_json()
            } else {
                profile.to_json()
            }
        }
        "compat" => profile.to_compat_json(),
        other => {
            eprintln!("unknown --format {other}");
            std::process::exit(2);
        }
    };
    let stdout = std::io::stdout();
    let mut lock = stdout.lock();
    let _ = writeln!(lock, "{payload}");
}
