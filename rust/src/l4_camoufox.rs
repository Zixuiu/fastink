//! A per-worker cgroup v2. The Python worker and all descendants inherit it.
//! On Windows, a Job Object applies the same memory limit.

#[cfg(unix)]
use std::ffi::CString;
#[cfg(unix)]
use std::fs::{self, File, OpenOptions};
#[cfg(unix)]
use std::io::Write;
use std::io;
#[cfg(unix)]
use std::mem::MaybeUninit;
#[cfg(unix)]
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
#[cfg(unix)]
use std::sync::atomic::{AtomicU64, Ordering};

use tokio::process::Command;
#[cfg(windows)]
use tokio::process::Child;

#[cfg(unix)]
static SERIAL: AtomicU64 = AtomicU64::new(0);

#[cfg(unix)]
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

#[cfg(not(unix))]
pub fn validate_cgroup_v2(_root: &Path) -> io::Result<()> {
    Err(io::Error::other("cgroup v2 is only available on Linux"))
}

#[derive(Clone)]
pub struct Limit {
    pub root: PathBuf,
    pub bytes: u64,
}

#[cfg(unix)]
pub struct Group(PathBuf);

#[cfg(unix)]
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
        unsafe { command.pre_exec(move || (&membership).write_all(b"0")) }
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
                "the L4 worker could not join the delegated cgroup",
            ));
        }
        Ok(())
    }
}

#[cfg(unix)]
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
            eprintln!("L4 cgroup cleanup failed: {error}");
        }
    }
}

#[cfg(windows)]
pub use job::Job as Group;

#[cfg(windows)]
mod job {
    use super::{io, Limit};
    use tokio::process::{Child, Command};
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
        SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JOB_OBJECT_LIMIT_JOB_MEMORY, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    };

    pub struct Job(HANDLE);

    unsafe impl Send for Job {}
    unsafe impl Sync for Job {}

    impl Job {
        pub fn create(limit: &Limit) -> io::Result<Self> {
            let handle = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
            if handle.is_null() {
                return Err(io::Error::last_os_error());
            }
            let job = Self(handle);
            let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { std::mem::zeroed() };
            info.BasicLimitInformation.LimitFlags =
                JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_JOB_MEMORY;
            info.JobMemoryLimit = limit.bytes as usize;
            let ok = unsafe {
                SetInformationJobObject(
                    handle,
                    JobObjectExtendedLimitInformation,
                    &info as *const _ as *const std::ffi::c_void,
                    std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                )
            };
            if ok == 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(job)
        }

        pub fn attach_command(&self, _command: &mut Command) -> io::Result<()> {
            Ok(())
        }

        pub fn attach_child(&self, child: &Child) -> io::Result<()> {
            let process = child
                .raw_handle()
                .ok_or_else(|| io::Error::other("worker process has no handle"))?;
            let ok = unsafe { AssignProcessToJobObject(self.0, process) };
            if ok == 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        }

        pub fn oom_kills(&self) -> u64 {
            0
        }

        pub async fn probe(_limit: &Limit) -> io::Result<()> {
            Ok(())
        }
    }

    impl Drop for Job {
        fn drop(&mut self) {
            unsafe { CloseHandle(self.0) };
        }
    }
}

