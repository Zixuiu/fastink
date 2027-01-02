//! Server-side storage for saved login state (cookies + localStorage).
//!
//! Persistence is opt-in: without `OBSCURA_STATE_DIR` every call fails. The
//! state name is restricted to a safe ASCII charset, and the file on disk is
//! addressed as `<slug>-<sha256 prefix>.json`, so no crafted name can escape
//! the state directory. Files hold cookie values, so they are written with
//! mode 0600 inside a 0700 directory and never logged.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use serde_json::Value;
use sha2::{Digest, Sha256};

pub const STATE_DIR_ENV: &str = "OBSCURA_STATE_DIR";
const MAX_NAME_LEN: usize = 64;
const MAX_FILE_BYTES: u64 = 8 * 1024 * 1024;
const STATE_VERSION: u64 = 1;

pub fn state_dir() -> Result<PathBuf, String> {
    match std::env::var(STATE_DIR_ENV) {
        Ok(value) if !value.trim().is_empty() => Ok(PathBuf::from(value.trim())),
        _ => Err(format!(
            "state persistence is disabled: set {STATE_DIR_ENV} to a server-side directory"
        )),
    }
}

pub fn validate_name(name: &str) -> Result<(), String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("state needs a non-empty `name`".into());
    }
    if name.len() > MAX_NAME_LEN {
        return Err(format!(
            "state name is longer than {MAX_NAME_LEN} characters"
        ));
    }
    if name.starts_with('.') || name.contains("..") || name.contains('/') || name.contains('\\') {
        return Err("state name must not contain path separators or `..`".into());
    }
    if !name
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
    {
        return Err("state name may only use ASCII letters, digits, `-`, `_` and `.`".into());
    }
    Ok(())
}

fn slug(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' || ch == '.' {
                ch
            } else {
                '-'
            }
        })
        .take(24)
        .collect();
    if cleaned.is_empty() {
        "state".to_string()
    } else {
        cleaned
    }
}

fn name_hash(name: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(name.as_bytes());
    hasher
        .finalize()
        .iter()
        .take(8)
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

pub fn state_file(dir: &Path, name: &str) -> Result<PathBuf, String> {
    validate_name(name)?;
    let name = name.trim();
    let path = dir.join(format!("{}-{}.json", slug(name), name_hash(name)));
    if path.parent() != Some(dir) {
        return Err("state path escaped the state directory".into());
    }
    Ok(path)
}

fn create_private_dir(dir: &Path) -> Result<(), String> {
    if dir.is_dir() {
        return Ok(());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        let mut builder = fs::DirBuilder::new();
        builder.recursive(true).mode(0o700);
        builder
            .create(dir)
            .map_err(|error| format!("cannot create state directory: {error}"))
    }
    #[cfg(not(unix))]
    {
        fs::create_dir_all(dir).map_err(|error| format!("cannot create state directory: {error}"))
    }
}

fn write_private(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options
        .open(path)
        .map_err(|error| format!("cannot open state file: {error}"))?;
    file.write_all(bytes)
        .map_err(|error| format!("cannot write state file: {error}"))?;
    file.sync_all()
        .map_err(|error| format!("cannot flush state file: {error}"))?;
    Ok(())
}

pub fn save(dir: &Path, name: &str, state: &Value) -> Result<(PathBuf, u64), String> {
    let path = state_file(dir, name)?;
    create_private_dir(dir)?;
    let mut body = serde_json::to_vec_pretty(state)
        .map_err(|error| format!("cannot encode state: {error}"))?;
    body.push(b'\n');
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    write_private(&tmp, &body)?;
    if let Err(error) = fs::rename(&tmp, &path) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("cannot write state file: {error}"));
    }
    Ok((path, body.len() as u64))
}

pub fn load(dir: &Path, name: &str) -> Result<Value, String> {
    let path = state_file(dir, name)?;
    let metadata = fs::metadata(&path).map_err(|_| format!("state `{}` not found", name.trim()))?;
    if metadata.len() > MAX_FILE_BYTES {
        return Err(format!("state `{}` is too large", name.trim()));
    }
    let raw = fs::read(&path).map_err(|error| format!("cannot read state file: {error}"))?;
    let value: Value = serde_json::from_slice(&raw)
        .map_err(|error| format!("state file is not valid JSON: {error}"))?;
    if value.get("version").and_then(Value::as_u64) != Some(STATE_VERSION) {
        return Err("unsupported state file version".into());
    }
    Ok(value)
}

pub fn clear(dir: &Path, name: &str) -> Result<bool, String> {
    let path = state_file(dir, name)?;
    match fs::remove_file(&path) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(format!("cannot remove state file: {error}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn scratch_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "fastink-state-test-{}-{}-{}",
            tag,
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn names_with_traversal_or_separators_are_rejected() {
        let long = "x".repeat(65);
        for bad in [
            "",
            "..",
            "../evil",
            "..\\evil",
            "a/b",
            "a\\b",
            ".hidden",
            "name with space",
            "semi;colon",
            long.as_str(),
        ] {
            assert!(
                validate_name(bad).is_err(),
                "expected `{bad}` to be rejected"
            );
        }
        for good in ["alice", "alice-1", "login_state.v2", "A1"] {
            assert!(validate_name(good).is_ok(), "expected `{good}` accepted");
        }
    }

    #[test]
    fn state_file_stays_inside_the_state_directory() {
        let dir = scratch_dir("path");
        for name in ["alice", "../evil", "a/b", "..", ".env"] {
            match state_file(&dir, name) {
                Ok(path) => {
                    assert_eq!(path.parent(), Some(dir.as_path()));
                    let file = path.file_name().unwrap().to_string_lossy().into_owned();
                    assert!(!file.contains('/') && !file.contains(".."));
                }
                Err(_) => assert!(validate_name(name).is_err()),
            }
        }
        let first = state_file(&dir, "alice").unwrap();
        let second = state_file(&dir, "bob").unwrap();
        assert_ne!(first, second);
        assert!(first
            .file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("alice-"));
    }

    #[test]
    fn save_load_clear_round_trip() {
        let dir = scratch_dir("roundtrip");
        let state = json!({
            "version": 1,
            "name": "alice",
            "url": "http://127.0.0.1:9/",
            "origins": {"http://127.0.0.1:9": {"token": "t-1"}},
            "cookies": [{"name": "session", "value": "abc", "domain": "127.0.0.1"}]
        });
        let (path, bytes) = save(&dir, "alice", &state).unwrap();
        assert!(bytes > 0);
        assert!(path.exists());
        let loaded = load(&dir, "alice").unwrap();
        assert_eq!(loaded["cookies"][0]["name"], "session");
        assert!(clear(&dir, "alice").unwrap());
        assert!(load(&dir, "alice").is_err());
        assert!(!clear(&dir, "alice").unwrap());
        let _ = fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn saved_state_file_is_private() {
        use std::os::unix::fs::PermissionsExt;
        let dir = scratch_dir("mode");
        let state = json!({"version": 1});
        let (path, _) = save(&dir, "alice", &state).unwrap();
        let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
        let dir_mode = fs::metadata(&dir).unwrap().permissions().mode() & 0o777;
        assert_eq!(dir_mode, 0o700);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn load_rejects_unknown_versions() {
        let dir = scratch_dir("version");
        let (path, _) = save(&dir, "alice", &json!({"version": 9})).unwrap();
        assert!(path.exists());
        assert!(load(&dir, "alice").is_err());
        let _ = fs::remove_dir_all(&dir);
    }
}
