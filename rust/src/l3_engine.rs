//! Chromium handles ordinary rendering before the optional Camoufox stage.

pub fn context_limit(cores: usize) -> usize {
    cores.min(4)
}
