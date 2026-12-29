//! OS-specific process limits and memory sampling.
//!
//! Linux uses cgroup v2 for the per-worker memory ceiling and `/proc` for RSS;
//! Windows uses a Job Object and a ToolHelp process snapshot instead.

#[cfg(unix)]
mod cgroup;
#[cfg(windows)]
mod job;
mod rss;

use std::path::PathBuf;

pub use rss::process_tree_rss;

/// The L3 worker context ceiling: CPU cores, capped at four.
pub fn context_limit(cores: usize) -> usize {
    cores.min(4)
}

#[cfg(unix)]
pub use cgroup::{configure_memory_cap, validate_cgroup_v2, Group};
#[cfg(windows)]
pub use job::Group;

/// A memory ceiling for one browser worker.
#[derive(Clone)]
pub struct Limit {
    pub root: PathBuf,
    pub bytes: u64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    #[test]
    fn samples_own_process_rss() {
        let (bytes, l4) = process_tree_rss(None);
        assert!(bytes > 0, "the service process must report RSS");
        assert_eq!(l4, 0);
    }

    #[test]
    fn attributes_child_tree_to_l4() {
        let python = if cfg!(windows) { "python" } else { "python3" };
        let Ok(mut child) = Command::new(python)
            .args(["-c", "import time; time.sleep(5)"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        else {
            return;
        };
        let deadline = Instant::now() + Duration::from_secs(2);
        let mut l4 = 0;
        while Instant::now() < deadline {
            l4 = process_tree_rss(Some(child.id())).1;
            if l4 > 0 {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let _ = child.kill();
        let _ = child.wait();
        assert!(l4 > 0, "the worker subtree must be attributed to L4");
    }
}
