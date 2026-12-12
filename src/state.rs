//! Player state: xp, streaks, per-card progress. Files are the database.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct State {
    #[serde(default)]
    pub player: Player,
    #[serde(default)]
    pub cards: BTreeMap<String, CardState>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Player {
    pub xp: u64,
    pub streak_days: u32,
    pub best_streak: u32,
    pub last_active: Option<String>,
    pub last_drawn: Option<String>,
    pub achievements: Vec<String>,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CardState {
    pub status: Status,
    pub draws: u32,
    pub last_drawn: Option<String>,
    pub completed: Option<String>,
    pub next_review: Option<String>,
    #[serde(default)]
    pub review_interval_days: u32,
    pub notes: String,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    #[default]
    Unseen,
    Drawn,
    Active,
    Done,
    Mastered,
}

pub fn data_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("XDG_DATA_HOME") {
        PathBuf::from(dir).join("hippo")
    } else {
        home_dir().join(".local/share/hippo")
    }
}

pub fn config_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("XDG_CONFIG_HOME") {
        PathBuf::from(dir).join("hippo")
    } else {
        home_dir().join(".config/hippo")
    }
}

fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn state_path() -> PathBuf {
    data_dir().join("state.toml")
}

impl State {
    pub fn load() -> (Self, Vec<String>) {
        let path = state_path();
        let mut warnings = Vec::new();
        let state = match std::fs::read_to_string(&path) {
            Ok(text) => match toml::from_str(&text) {
                Ok(state) => state,
                Err(err) => {
                    warnings.push(format!("☾ state didn't parse ({err}) - starting fresh"));
                    State::default()
                }
            },
            Err(_) => State::default(),
        };
        (state, warnings)
    }

    pub fn save(&self) -> std::io::Result<()> {
        let path = state_path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let text = toml::to_string(self)
            .map_err(|err| std::io::Error::new(std::io::ErrorKind::Other, err))?;
        let tmp = path.with_extension("toml.tmp");
        std::fs::write(&tmp, text)?;
        std::fs::rename(&tmp, &path)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_roundtrip() {
        let mut state = State::default();
        state.player.xp = 340;
        state.player.streak_days = 5;
        state.cards.insert(
            "ai-agent-loop".into(),
            CardState {
                status: Status::Done,
                next_review: Some("2026-12-14".into()),
                ..Default::default()
            },
        );

        let text = toml::to_string(&state).unwrap();
        let back: State = toml::from_str(&text).unwrap();
        assert_eq!(back.player.xp, 340);
        assert_eq!(back.player.streak_days, 5);
        assert_eq!(back.cards["ai-agent-loop"].status, Status::Done);
    }

    #[test]
    fn missing_fields_default() {
        let state: State = toml::from_str("[player]\nxp = 10\n").unwrap();
        assert_eq!(state.player.xp, 10);
        assert_eq!(state.cards.len(), 0);
        assert_eq!(state.player.streak_days, 0);
    }
}
