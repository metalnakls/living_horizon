//! Preserve setting values before the game's current-value store changes.
use std::{fs, io, path::Path};
pub fn default_for(key: &str) -> Option<&'static str> {
    match key {
        "easter_eggs" | "sky_birds" | "distant_mobs" | "distant_entities" | "distant_players"
        | "offline_players" | "offline_life" | "offline_names" | "bird_flocks" | "bird_geese" | "bird_raptors" | "bird_bats" | "bird_parrots" | "bird_pigeons" | "bird_gulls" | "bird_robins" | "bird_tits" | "bird_ducks" => Some("true"),
        "offline_limit" => Some("256"),
        "offline_roam" => Some("50"),
        "bird_density" => Some("100"),
        "bird_distance" => Some("800"),
        "bird_height" => Some("30"),
        "bird_size" => Some("1"),
        "mob_distance" => Some("512"),
        "entity_distance" | "player_distance" => Some("4000"),
        _ => None,
    }
}
fn valid(key: &str, value: &str) -> bool {
    match key {
        "easter_eggs" | "sky_birds" | "distant_mobs" | "distant_entities" | "distant_players"
        | "offline_players" | "offline_life" | "offline_names" | "bird_flocks" | "bird_geese" | "bird_raptors" | "bird_bats" | "bird_parrots" | "bird_pigeons" | "bird_gulls" | "bird_robins" | "bird_tits" | "bird_ducks" => {
            matches!(value, "true" | "false")
        }
        "offline_roam" | "offline_limit" | "bird_density" | "bird_distance" | "bird_height"
        | "bird_size" | "mob_distance" | "entity_distance" | "player_distance" => {
            let Ok(n) = value.parse::<f64>() else {
                return false;
            };
            let (min, max) = match key {
                "offline_limit" => (0., 1001.),
                "offline_roam" => (8., 128.),
                "bird_density" => (0., 500.),
                "bird_distance" => (100., 3000.),
                "bird_height" => (0., 200.),
                "bird_size" => (1., 6.),
                _ => (0., 4000.),
            };
            n.is_finite() && n.fract() == 0.0 && (min..=max).contains(&n)
        }
        _ => false,
    }
}
pub fn protect(current: &Path, history: &Path, key: &str, next: &str) -> io::Result<()> {
    if !valid(key, next) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid setting",
        ));
    }
    let default = default_for(key)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "unknown setting"))?;
    let previous = match fs::symlink_metadata(current) {
        Ok(m) if m.is_file() && m.len() <= 1024 => fs::read_to_string(current)?,
        Ok(_) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "unsafe setting file",
            ));
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => default.to_owned(),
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
    fn ranges_have_original_defaults_and_reject_invalid_values() {
        assert_eq!(default_for("offline_roam"), Some("50"));
        assert!(valid("offline_roam", "8") && valid("offline_roam", "128"));
        assert!(!valid("offline_roam", "7") && !valid("offline_roam", "129"));
        assert_eq!(default_for("offline_limit"), Some("256"));
        assert!(valid("offline_limit", "0") && valid("offline_limit", "1001"));
        assert!(!valid("offline_limit", "1002") && !valid("offline_limit", "1.5"));
        assert_eq!(default_for("offline_life"), Some("true"));
        assert!(valid("offline_life", "true") && valid("offline_life", "false"));
        assert_eq!(default_for("offline_players"), Some("true"));
        assert!(valid("offline_players", "true") && valid("offline_players", "false"));
        assert!(!valid("offline_players", "invalid"));
        assert_eq!(default_for("bird_density"), Some("100"));
        assert_eq!(default_for("bird_distance"), Some("800"));
        assert_eq!(default_for("bird_height"), Some("30"));
        assert_eq!(default_for("bird_size"), Some("1"));
        assert_eq!(default_for("mob_distance"), Some("512"));
        assert_eq!(default_for("entity_distance"), Some("4000"));
        assert_eq!(default_for("player_distance"), Some("4000"));
        assert!(
            valid("mob_distance", "0")
                && valid("player_distance", "4000")
                && !valid("entity_distance", "4001")
        );
        assert!(valid("bird_density", "0") && valid("bird_density", "500"));
        assert!(valid("bird_distance", "3000") && !valid("bird_distance", "99"));
        assert!(!valid("bird_size", "NaN") && !valid("bird_size", "2.5") && !valid("../x", "1"));
    }
    #[test]
    fn preserves_previous_and_next_and_refuses_damage() {
        let dir = std::env::temp_dir().join(format!("living-setting-test-{}", std::process::id()));
        let _ = fs::create_dir(&dir);
        let current = dir.join("current");
        let history = dir.join("history");
        protect(&current, &history, "sky_birds", "false").unwrap();
        let r = crate::journal::read(&history).unwrap();
        assert_eq!(r.previous.as_deref(), Some(&b"true"[..]));
        assert_eq!(r.current.as_deref(), Some(&b"false"[..]));
        fs::write(&current, "false").unwrap();
        verify(&current, &history, "false").unwrap();
        assert!(verify(&current, &history, "true").is_err());
        protect(&current, &history, "sky_birds", "true").unwrap();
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
        assert!(protect(&current, &history, "sky_birds", "false").is_err());
        fs::remove_dir_all(dir).unwrap();
    }
}
