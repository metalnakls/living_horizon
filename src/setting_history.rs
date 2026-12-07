//! Preserve setting values before the game's current-value store changes.
use std::{fs, io, path::Path};
pub fn protect(current: &Path, history: &Path, next: &str) -> io::Result<()> {
    if !matches!(next, "true" | "false") {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid setting",
        ));
    }
    let previous = match fs::symlink_metadata(current) {
        Ok(m) if m.is_file() && m.len() <= 1024 => fs::read_to_string(current)?,
        Ok(_) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "unsafe setting file",
            ));
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => "true".to_owned(),
        Err(e) => return Err(e),
    };
    crate::journal::append(history, previous.as_bytes())?;
    crate::journal::append(history, next.as_bytes())?;
    let revisions = crate::journal::read(history)?;
    if revisions.damaged
        || revisions.current.as_deref() != Some(next.as_bytes())
        || (previous != next && revisions.previous.as_deref() != Some(previous.as_bytes()))
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "setting history verification failed",
        ));
    }
    Ok(())
}
/// Read back the current setting and its committed history after the game writes it.
pub fn verify(current: &Path, history: &Path, expected: &str) -> io::Result<()> {
    let stored = fs::read_to_string(current)?;
    let versions = crate::journal::read(history)?;
    if stored != expected
        || versions.damaged
        || versions.current.as_deref() != Some(expected.as_bytes())
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "setting readback verification failed",
        ));
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preserves_previous_and_next_and_refuses_damage() {
        let dir = std::env::temp_dir().join(format!("living-setting-test-{}", std::process::id()));
        let _ = fs::create_dir(&dir);
        let current = dir.join("current");
        let history = dir.join("history");
        protect(&current, &history, "false").unwrap();
        let r = crate::journal::read(&history).unwrap();
        assert_eq!(r.previous.as_deref(), Some(&b"true"[..]));
        assert_eq!(r.current.as_deref(), Some(&b"false"[..]));
        fs::write(&current, "false").unwrap();
        verify(&current, &history, "false").unwrap();
        assert!(verify(&current, &history, "true").is_err());
        protect(&current, &history, "true").unwrap();
        let r = crate::journal::read(&history).unwrap();
        assert_eq!(r.previous.as_deref(), Some(&b"false"[..]));
        assert_eq!(r.current.as_deref(), Some(&b"true"[..]));
        use std::io::Write;
        fs::OpenOptions::new()
            .append(true)
            .open(&history)
            .unwrap()
            .write_all(b"bad")
            .unwrap();
        assert!(protect(&current, &history, "false").is_err());
        fs::remove_dir_all(dir).unwrap();
    }
}
