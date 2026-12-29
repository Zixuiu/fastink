//! Resource limits for the service and ordinary browser worker.

use std::fs;
use std::io;
use std::path::Path;

use crate::l4_camoufox::validate_cgroup_v2;

pub fn context_limit(cores: usize) -> usize {
    cores.min(4)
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
