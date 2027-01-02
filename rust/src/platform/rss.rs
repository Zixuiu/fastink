#[cfg(unix)]
mod unix {
    use std::collections::HashSet;
    use std::fs;

    /// Proportional set size of the process tree: `/proc/<pid>/smaps_rollup`
    /// `Pss:` when the kernel exposes it, else the process's `VmRSS`.
    pub fn process_tree_pss(_backend_worker: Option<u32>) -> u64 {
        let mut pending = vec![std::process::id()];
        let mut seen = HashSet::new();
        let mut kib = 0_u64;
        while let Some(pid) = pending.pop() {
            if !seen.insert(pid) {
                continue;
            }
            let pss = fs::read_to_string(format!("/proc/{pid}/smaps_rollup"))
                .ok()
                .and_then(|rollup| {
                    rollup
                        .lines()
                        .find_map(|line| line.strip_prefix("Pss:"))
                        .and_then(|rest| rest.split_whitespace().next())
                        .and_then(|amount| amount.parse::<u64>().ok())
                })
                .or_else(|| {
                    fs::read_to_string(format!("/proc/{pid}/status"))
                        .ok()
                        .and_then(|status| {
                            status
                                .lines()
                                .find_map(|line| line.strip_prefix("VmRSS:"))
                                .and_then(|rest| rest.split_whitespace().next())
                                .and_then(|amount| amount.parse::<u64>().ok())
                        })
                })
                .unwrap_or(0);
            kib += pss;
            if let Ok(tasks) = fs::read_dir(format!("/proc/{pid}/task")) {
                for task in tasks.flatten() {
                    if let Ok(children) = fs::read_to_string(task.path().join("children")) {
                        pending.extend(
                            children
                                .split_whitespace()
                                .filter_map(|id| id.parse::<u32>().ok()),
                        );
                    }
                }
            }
        }
        kib * 1024
    }

    pub fn process_tree_rss(backend_worker: Option<u32>) -> (u64, u64) {
        let mut pending = vec![(std::process::id(), false)];
        let mut seen = HashSet::new();
        let mut kib = [0_u64; 2];
        while let Some((pid, parent_in_backend)) = pending.pop() {
            if !seen.insert(pid) {
                continue;
            }
            let in_backend = parent_in_backend || backend_worker == Some(pid);
            if let Ok(status) = fs::read_to_string(format!("/proc/{pid}/status")) {
                if let Some(value) = status.lines().find_map(|line| line.strip_prefix("VmRSS:")) {
                    if let Some(amount) = value
                        .split_whitespace()
                        .next()
                        .and_then(|n| n.parse::<u64>().ok())
                    {
                        kib[usize::from(in_backend)] += amount;
                    }
                }
            }
            // Linux tracks children per thread. The Tokio worker that launched
            // Python need not be the process's main thread.
            if let Ok(tasks) = fs::read_dir(format!("/proc/{pid}/task")) {
                for task in tasks.flatten() {
                    if let Ok(children) = fs::read_to_string(task.path().join("children")) {
                        pending.extend(
                            children
                                .split_whitespace()
                                .filter_map(|id| id.parse::<u32>().ok())
                                .map(|child| (child, in_backend)),
                        );
                    }
                }
            }
        }
        (kib[0] * 1024, kib[1] * 1024)
    }
}

#[cfg(windows)]
mod windows {
    use std::collections::{HashMap, HashSet};

    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };
    use windows_sys::Win32::System::ProcessStatus::{
        GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS,
    };
    use windows_sys::Win32::System::Threading::{
        OpenProcess, PROCESS_QUERY_INFORMATION, PROCESS_VM_READ,
    };

    /// Windows has no proportional set size; the working set stands in.
    pub fn process_tree_pss(backend_worker: Option<u32>) -> u64 {
        process_tree_rss(backend_worker).0
    }

    pub fn process_tree_rss(backend_worker: Option<u32>) -> (u64, u64) {
        let children = process_children();
        let mut pending = vec![(std::process::id(), false)];
        let mut seen = HashSet::new();
        let mut bytes = [0_u64; 2];
        while let Some((pid, parent_in_backend)) = pending.pop() {
            if !seen.insert(pid) {
                continue;
            }
            let in_backend = parent_in_backend || backend_worker == Some(pid);
            bytes[usize::from(in_backend)] += working_set(pid);
            if let Some(kids) = children.get(&pid) {
                pending.extend(kids.iter().map(|&child| (child, in_backend)));
            }
        }
        (bytes[0], bytes[1])
    }

    fn process_children() -> HashMap<u32, Vec<u32>> {
        let mut children: HashMap<u32, Vec<u32>> = HashMap::new();
        let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
        if snapshot == INVALID_HANDLE_VALUE {
            return children;
        }
        let mut entry: PROCESSENTRY32W = unsafe { std::mem::zeroed() };
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut found = unsafe { Process32FirstW(snapshot, &mut entry) } != 0;
        while found {
            children
                .entry(entry.th32ParentProcessID)
                .or_default()
                .push(entry.th32ProcessID);
            found = unsafe { Process32NextW(snapshot, &mut entry) } != 0;
        }
        unsafe { CloseHandle(snapshot) };
        children
    }

    fn working_set(pid: u32) -> u64 {
        let handle: HANDLE =
            unsafe { OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, 0, pid) };
        if handle.is_null() {
            return 0;
        }
        let mut counters = PROCESS_MEMORY_COUNTERS {
            cb: std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
            ..PROCESS_MEMORY_COUNTERS::default()
        };
        let ok = unsafe { GetProcessMemoryInfo(handle, &mut counters, counters.cb) };
        unsafe { CloseHandle(handle) };
        if ok == 0 {
            0
        } else {
            counters.WorkingSetSize as u64
        }
    }
}

#[cfg(unix)]
pub use unix::{process_tree_pss, process_tree_rss};
#[cfg(windows)]
pub use windows::{process_tree_pss, process_tree_rss};
