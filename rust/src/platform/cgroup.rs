use std::ffi::CString;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::mem::MaybeUninit;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use tokio::process::{Child, Command};

use super::Limit;

static SERIAL: AtomicU64 = AtomicU64::new(0);

pub fn validate_cgroup_v2(root: &Path) -> io::Result<()> {
    let path = CString::new(root.as_os_str().as_bytes())?;
    let mut info = MaybeUninit::<libc::statfs>::uninit();
    // statfs initializes the structure on success.
    if unsafe { libc::statfs(path.as_ptr(), info.as_mut_ptr()) } != 0 {
        return Err(io::Error::last_os_error());
    }
    if unsafe { info.assume_init() }.f_type != libc::CGROUP2_SUPER_MAGIC {
        return Err(io::Error::other("the delegated path must be on cgroup v2"));
    }
    Ok(())
}

/// cgroup v2 memory ceiling for the current process, walking up from the
/// process cgroup until a numeric `memory.max` is found.
pub fn memory_max() -> Option<u64> {
    let membership = fs::read_to_string("/proc/self/cgroup").ok()?;
    let relative = membership
        .lines()
        .find_map(|line| line.strip_prefix("0::"))?
        .trim()
        .trim_start_matches('/');
    let mut path = PathBuf::from("/sys/fs/cgroup");
    if !relative.is_empty() {
        path.push(relative);
    }
    loop {
        if let Ok(value) = fs::read_to_string(path.join("memory.max")) {
            if let Ok(bytes) = value.trim().parse::<u64>() {
                return Some(bytes);
            }
        }
        if !path.pop() || path.as_os_str() == "/sys/fs/cgroup" {
            return None;
        }
    }
}

pub fn configure_memory_cap(group: &Path, bytes: u64) -> io::Result<()> {
    validate_cgroup_v2(group)?;
    let members = fs::read_to_string(group.join("cgroup.procs"))?;
    let pid = std::process::id().to_string();
    if !members.split_whitespace().eq([pid.as_str()]) {
        return Err(io::Error::other(
            "the main cgroup must be a dedicated leaf containing only the FastInk process",
        ));
    }
    if fs::read_to_string(group.join("cgroup.stat"))?
        .lines()
        .find_map(|line| line.strip_prefix("nr_descendants "))
        != Some("0")
    {
        return Err(io::Error::other("the main cgroup must have no descendants"));
    }
    fs::write(group.join("memory.max"), bytes.to_string())
}

/// A cgroup v2 leaf that contains one worker and all of its descendants.
pub struct Group(PathBuf);

impl Group {
    pub fn create(limit: &Limit) -> io::Result<Self> {
        let serial = SERIAL.fetch_add(1, Ordering::Relaxed);
        let path = limit
            .root
            .join(format!("fastink-{}-{serial}", std::process::id()));
        fs::create_dir(&path)?;
        let group = Self(path);
        fs::write(group.0.join("memory.max"), limit.bytes.to_string())?;
        fs::write(group.0.join("memory.oom.group"), "1")?;
        group.membership()?;
        OpenOptions::new()
            .write(true)
            .open(group.0.join("cgroup.kill"))?;
        Ok(group)
    }

    fn membership(&self) -> io::Result<File> {
        OpenOptions::new()
            .write(true)
            .open(self.0.join("cgroup.procs"))
    }

    pub fn attach_command(&self, command: &mut Command) -> io::Result<()> {
        let membership = self.membership()?;
        // The kernel treats 0 as the calling process, so the worker is
        // attached before exec and cannot launch an unrestricted child.
        unsafe { command.pre_exec(move || (&membership).write_all(b"0")) };
        Ok(())
    }

    pub fn attach_child(&self, _child: &Child) -> io::Result<()> {
        Ok(())
    }

    pub fn oom_kills(&self) -> u64 {
        fs::read_to_string(self.0.join("memory.events"))
            .ok()
            .and_then(|events| {
                events
                    .lines()
                    .find_map(|line| line.strip_prefix("oom_group_kill ")?.parse().ok())
                    .or_else(|| {
                        events
                            .lines()
                            .find_map(|line| line.strip_prefix("oom_kill ")?.parse().ok())
                    })
            })
            .unwrap_or(0)
    }

    pub async fn probe(limit: &Limit) -> io::Result<()> {
        validate_cgroup_v2(&limit.root)?;
        let controllers = fs::read_to_string(limit.root.join("cgroup.subtree_control"))?;
        if !controllers.split_whitespace().any(|name| name == "memory") {
            return Err(io::Error::other(
                "the delegated cgroup must enable the memory controller",
            ));
        }
        let group = Self::create(limit)?;
        let mut command = Command::new("/bin/true");
        group.attach_command(&mut command)?;
        if !command.status().await?.success() {
            return Err(io::Error::other(
                "the backend worker could not join the delegated cgroup",
            ));
        }
        Ok(())
    }
}

impl Drop for Group {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_dir(&self.0) {
            if error.raw_os_error() == Some(libc::EBUSY) {
                let _ = fs::write(self.0.join("cgroup.kill"), "1");
                for _ in 0..25 {
                    if fs::remove_dir(&self.0).is_ok() {
                        return;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(10));
                }
            }
            eprintln!("backend cgroup cleanup failed: {error}");
        }
    }
}
