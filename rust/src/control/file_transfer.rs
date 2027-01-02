//! Server-side path policy for the `upload` and `download` page actions.
//!
//! Uploads read only files inside `OBSCURA_UPLOAD_DIR`; downloads land only
//! inside `OBSCURA_DOWNLOAD_DIR`. Both directories are opt-in: when the
//! variable is unset the action fails with a clear reason (HTTP 422). Every
//! path is canonicalised before the containment check, so `..` traversal and
//! symlinks pointing outside the root are rejected. Executable extensions are
//! denied for uploads, and single-file / total / download-size caps come from
//! the environment with conservative defaults.

use std::fs;
use std::io::Read;
use std::path::{Component, Path, PathBuf};

use sha2::{Digest, Sha256};

pub const UPLOAD_DIR_ENV: &str = "OBSCURA_UPLOAD_DIR";
pub const DOWNLOAD_DIR_ENV: &str = "OBSCURA_DOWNLOAD_DIR";
pub const UPLOAD_MAX_BYTES_ENV: &str = "OBSCURA_UPLOAD_MAX_BYTES";
pub const UPLOAD_MAX_TOTAL_BYTES_ENV: &str = "OBSCURA_UPLOAD_MAX_TOTAL_BYTES";
pub const DOWNLOAD_MAX_BYTES_ENV: &str = "OBSCURA_DOWNLOAD_MAX_BYTES";

pub const MAX_UPLOAD_FILES: usize = 10;
pub const DEFAULT_MAX_UPLOAD_BYTES: u64 = 32 * 1024 * 1024;
pub const DEFAULT_MAX_UPLOAD_TOTAL_BYTES: u64 = 64 * 1024 * 1024;
pub const DEFAULT_MAX_DOWNLOAD_BYTES: u64 = 64 * 1024 * 1024;

/// Extensions that are never accepted as upload input. Case-insensitive.
pub const DENIED_UPLOAD_EXTENSIONS: &[&str] = &[
    "exe", "dll", "so", "dylib", "bat", "cmd", "com", "scr", "msi", "ps1", "vbs", "vbe", "jar",
    "sh", "bash", "zsh", "app", "pkg", "deb", "rpm", "apk", "php", "phtml", "jsp", "asp", "aspx",
    "cgi",
];

fn env_limit(name: &str, default: u64) -> u64 {
    std::env::var(name)
        .ok()
        .and_then(|value| value.trim().parse::<u64>().ok())
        .filter(|value| *value > 0)
        .unwrap_or(default)
}

pub fn max_upload_bytes() -> u64 {
    env_limit(UPLOAD_MAX_BYTES_ENV, DEFAULT_MAX_UPLOAD_BYTES)
}

pub fn max_upload_total_bytes() -> u64 {
    env_limit(UPLOAD_MAX_TOTAL_BYTES_ENV, DEFAULT_MAX_UPLOAD_TOTAL_BYTES)
}

pub fn max_download_bytes() -> u64 {
    env_limit(DOWNLOAD_MAX_BYTES_ENV, DEFAULT_MAX_DOWNLOAD_BYTES)
}

fn configured_root(var: &str, label: &str) -> Result<PathBuf, String> {
    let raw = match std::env::var(var) {
        Ok(value) if !value.trim().is_empty() => value,
        _ => {
            return Err(format!(
                "{label} is disabled: set {var} to a server-side directory"
            ))
        }
    };
    let root = PathBuf::from(raw.trim());
    fs::create_dir_all(&root)
        .map_err(|error| format!("cannot create {label} directory: {error}"))?;
    root.canonicalize()
        .map_err(|error| format!("cannot resolve {label} directory: {error}"))
}

pub fn upload_root() -> Result<PathBuf, String> {
    configured_root(UPLOAD_DIR_ENV, "upload")
}

pub fn download_root() -> Result<PathBuf, String> {
    configured_root(DOWNLOAD_DIR_ENV, "download")
}

fn has_parent_component(path: &Path) -> bool {
    path.components()
        .any(|component| matches!(component, Component::ParentDir))
}

pub fn extension_denied(path: &Path) -> bool {
    let Some(extension) = path.extension().and_then(|value| value.to_str()) else {
        return false;
    };
    let lower = extension.to_ascii_lowercase();
    DENIED_UPLOAD_EXTENSIONS.contains(&lower.as_str())
}

fn contains(root: &Path, candidate: &Path) -> bool {
    candidate != root && candidate.starts_with(root)
}

/// Validates one upload path and returns its canonical absolute path and size.
/// Relative paths are resolved against the upload root; absolute paths must
/// already sit inside the root.
pub fn resolve_upload_file(
    root: &Path,
    raw: &str,
    max_bytes: u64,
) -> Result<(PathBuf, u64), String> {
    let raw = raw.trim();
    if raw.is_empty() {
        return Err("upload needs non-empty file paths".into());
    }
    if raw.contains('\0') {
        return Err("upload path contains a NUL byte".into());
    }
    let requested = Path::new(raw);
    if has_parent_component(requested) {
        return Err(format!(
            "upload path `{raw}` is rejected: `..` traversal is not allowed"
        ));
    }
    let candidate = if requested.is_absolute() {
        requested.to_path_buf()
    } else {
        root.join(requested)
    };
    let canonical = candidate
        .canonicalize()
        .map_err(|_| format!("upload file `{raw}` does not exist"))?;
    if !contains(root, &canonical) {
        return Err(format!(
            "upload path `{raw}` is rejected: outside {UPLOAD_DIR_ENV}"
        ));
    }
    let metadata =
        fs::metadata(&canonical).map_err(|error| format!("cannot stat `{raw}`: {error}"))?;
    if !metadata.is_file() {
        return Err(format!("upload path `{raw}` is not a regular file"));
    }
    if extension_denied(&canonical) {
        return Err(format!(
            "upload file `{raw}` is rejected: extension is on the denylist"
        ));
    }
    let size = metadata.len();
    if size > max_bytes {
        return Err(format!(
            "upload file `{raw}` is {size} bytes, above the {max_bytes} byte limit"
        ));
    }
    Ok((canonical, size))
}

/// Validates the optional `save_dir` for a download and creates it if needed.
/// The returned directory is canonical and guaranteed to be inside the root.
pub fn resolve_download_dir(root: &Path, save_dir: Option<&str>) -> Result<PathBuf, String> {
    let Some(raw) = save_dir
        .map(str::trim)
        .filter(|value| !value.is_empty() && *value != ".")
    else {
        return Ok(root.to_path_buf());
    };
    if raw.contains('\0') {
        return Err("save_dir contains a NUL byte".into());
    }
    let requested = Path::new(raw);
    if requested.is_absolute() {
        return Err("save_dir must be a relative directory inside the download root".into());
    }
    if has_parent_component(requested)
        || requested
            .components()
            .any(|component| matches!(component, Component::RootDir | Component::Prefix(_)))
    {
        return Err(format!(
            "save_dir `{raw}` is rejected: traversal is not allowed"
        ));
    }
    let joined = root.join(requested);
    fs::create_dir_all(&joined).map_err(|error| format!("cannot create save_dir: {error}"))?;
    let canonical = joined
        .canonicalize()
        .map_err(|error| format!("cannot resolve save_dir: {error}"))?;
    if canonical != root && !canonical.starts_with(root) {
        return Err(format!(
            "save_dir `{raw}` is rejected: outside {DOWNLOAD_DIR_ENV}"
        ));
    }
    if !canonical.is_dir() {
        return Err(format!("save_dir `{raw}` is not a directory"));
    }
    Ok(canonical)
}

/// A downloaded file name from the browser must be a plain file name.
pub fn sanitize_download_name(name: &str) -> Result<&str, String> {
    let name = name.trim();
    if name.is_empty() || name == "." || name == ".." {
        return Err("download reported an invalid file name".into());
    }
    if name.contains('/') || name.contains('\\') || name.contains('\0') {
        return Err("download file name must not contain path separators".into());
    }
    Ok(name)
}

pub fn sha256_file(path: &Path) -> Result<(String, u64), String> {
    let mut file = fs::File::open(path).map_err(|error| format!("cannot open file: {error}"))?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    let mut total = 0u64;
    loop {
        let read = file
            .read(&mut buffer)
            .map_err(|error| format!("cannot read file: {error}"))?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
        total += read as u64;
    }
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest {
        hex.push_str(&format!("{byte:02x}"));
    }
    Ok((hex, total))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn scratch(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "fastink-transfer-{tag}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn upload_rejects_traversal_symlinks_and_denied_extensions() {
        let root = scratch("upload").canonicalize().unwrap();
        let outside = root.parent().unwrap().join(format!(
            "fastink-outside-{}-{}.txt",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::write(&outside, b"secret").unwrap();
        fs::write(root.join("ok.txt"), b"hello").unwrap();
        fs::write(root.join("evil.exe"), b"MZ").unwrap();
        let link = root.join("escape.txt");
        #[cfg(unix)]
        std::os::unix::fs::symlink(&outside, &link).unwrap();

        let (path, size) = resolve_upload_file(&root, "ok.txt", 1024).unwrap();
        assert_eq!(path, root.join("ok.txt"));
        assert_eq!(size, 5);
        assert!(resolve_upload_file(&root, "../escape.txt", 1024).is_err());
        assert!(resolve_upload_file(&root, outside.to_str().unwrap(), 1024).is_err());
        assert!(resolve_upload_file(&root, "escape.txt", 1024).is_err());
        assert!(resolve_upload_file(&root, "evil.exe", 1024).is_err());
        assert!(resolve_upload_file(&root, "missing.txt", 1024).is_err());
        assert!(resolve_upload_file(&root, "ok.txt", 4).is_err());
        let _ = fs::remove_file(&outside);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn download_dir_stays_inside_the_root() {
        let root = scratch("download").canonicalize().unwrap();
        let pure = resolve_download_dir(&root, None).unwrap();
        assert_eq!(pure, root);
        let nested = resolve_download_dir(&root, Some("invoices/2027")).unwrap();
        assert!(nested.starts_with(&root));
        assert!(nested.is_dir());
        assert!(resolve_download_dir(&root, Some("../escape")).is_err());
        assert!(resolve_download_dir(&root, Some("/tmp")).is_err());
        assert!(sanitize_download_name("report.pdf").is_ok());
        assert!(sanitize_download_name("../report.pdf").is_err());
        assert!(sanitize_download_name("a/b").is_err());
        let _ = fs::remove_dir_all(&root);
    }
}
