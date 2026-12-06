//! Persisted settings and recent picks, as JSON under Application Support.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::color::{Format, Rgb};

pub const BUNDLE_ID: &str = "si.timrekelj.pipette";
pub const MAX_RECENT: usize = 8;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Saved {
    pub format: Format,
    /// Newest first.
    pub recent: Vec<Rgb>,
}

impl Saved {
    /// Records a pick as the newest recent color: an equal color moves to the front, and only
    /// the last [`MAX_RECENT`] are kept.
    pub fn push_recent(&mut self, color: Rgb) {
        self.recent.retain(|c| *c != color);
        self.recent.insert(0, color);
        self.recent.truncate(MAX_RECENT);
    }
}

pub fn default_path() -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    Some(
        PathBuf::from(home)
            .join("Library/Application Support")
            .join(BUNDLE_ID)
            .join("state.json"),
    )
}

/// Reads the saved state; a missing or unreadable file gives the defaults.
pub fn load(path: &Path) -> Saved {
    let Ok(bytes) = std::fs::read(path) else {
        return Saved::default();
    };
    match serde_json::from_slice(&bytes) {
        Ok(saved) => saved,
        Err(err) => {
            eprintln!("pipette: ignoring unreadable {}: {err}", path.display());
            Saved::default()
        }
    }
}

pub fn save(path: &Path, saved: &Saved) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let json = serde_json::to_vec_pretty(saved).map_err(std::io::Error::other)?;
    // Write beside the target and rename, so a crash never leaves half a file.
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, json)?;
    std::fs::rename(&tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_file(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("pipette-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir.join("state.json")
    }

    #[test]
    fn defaults_to_hex_and_nothing_recent() {
        let saved = Saved::default();
        assert_eq!(saved.format, Format::Hex);
        assert!(saved.recent.is_empty());
    }

    #[test]
    fn recent_is_newest_first_deduplicated_and_capped() {
        let mut saved = Saved::default();
        for i in 0..12u8 {
            saved.push_recent(Rgb::new(i, 0, 0));
        }
        assert_eq!(saved.recent.len(), MAX_RECENT);
        assert_eq!(saved.recent[0], Rgb::new(11, 0, 0));
        assert_eq!(saved.recent[MAX_RECENT - 1], Rgb::new(4, 0, 0));

        saved.push_recent(Rgb::new(7, 0, 0));
        assert_eq!(saved.recent[0], Rgb::new(7, 0, 0));
        assert_eq!(
            saved
                .recent
                .iter()
                .filter(|c| **c == Rgb::new(7, 0, 0))
                .count(),
            1
        );
        assert_eq!(saved.recent.len(), MAX_RECENT);
    }

    #[test]
    fn round_trips_through_disk() {
        let path = temp_file("roundtrip");
        let mut saved = Saved {
            format: Format::Hsl,
            recent: Vec::new(),
        };
        saved.push_recent(Rgb::new(30, 144, 255));
        save(&path, &saved).unwrap();
        assert_eq!(load(&path), saved);
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn json_shape_is_stable() {
        let json = serde_json::to_string(&Saved {
            format: Format::Rgb,
            recent: vec![Rgb::new(1, 2, 3)],
        })
        .unwrap();
        assert_eq!(json, r#"{"format":"rgb","recent":[{"r":1,"g":2,"b":3}]}"#);
    }

    #[test]
    fn missing_or_corrupt_files_give_defaults() {
        let path = temp_file("corrupt");
        assert_eq!(load(&path), Saved::default());
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"not json").unwrap();
        assert_eq!(load(&path), Saved::default());
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn missing_fields_fall_back_to_defaults() {
        let saved: Saved = serde_json::from_str(r#"{"recent":[]}"#).unwrap();
        assert_eq!(saved.format, Format::Hex);
    }
}
