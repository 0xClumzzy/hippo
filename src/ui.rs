//! Terminal styling: pastel truecolor, hand-rolled ANSI, hug-inspired.

use std::io::IsTerminal;
use std::sync::OnceLock;

const RESET: &str = "\x1b[0m";

pub const PINK: (u8, u8, u8) = (255, 143, 171);
pub const LAVENDER: (u8, u8, u8) = (196, 181, 253);
pub const MINT: (u8, u8, u8) = (168, 230, 207);
pub const BUTTER: (u8, u8, u8) = (255, 232, 163);
pub const RED: (u8, u8, u8) = (255, 99, 99);

/// Unicode text symbols (dingbats), not emoji: monochrome, single-width-ish,
/// and they take the terminal color.
pub mod glyph {
    pub const HEART: &str = "♡";
    pub const HEART_FILLED: &str = "♥";
    pub const FLOWER: &str = "❀";
    pub const RESOURCE: &str = "☙";
    pub const PENCIL: &str = "✎";
    pub const MOON: &str = "☾";
    pub const STAR: &str = "★";
    pub const STAR_OPEN: &str = "☆";
    pub const SPARK: &str = "✧";
    pub const CHECK: &str = "✓";
    pub const CROSS: &str = "✖";
    pub const DOT: &str = "·";
}

fn rgb(color: (u8, u8, u8)) -> String {
    format!("\x1b[38;2;{};{};{}m", color.0, color.1, color.2)
}

fn supports_color() -> bool {
    if std::env::var_os("NO_COLOR").is_some() {
        return false;
    }
    if std::env::var("TERM").is_ok_and(|term| term == "dumb") {
        return false;
    }
    std::io::stdout().is_terminal()
}

pub fn color() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(supports_color)
}

pub fn paint(text: &str, color: (u8, u8, u8)) -> String {
    if self::color() {
        format!("{}{text}{RESET}", rgb(color))
    } else {
        text.to_string()
    }
}

pub fn dim(text: &str) -> String {
    if color() {
        format!("\x1b[2m{text}{RESET}")
    } else {
        text.to_string()
    }
}

pub fn bold(text: &str) -> String {
    if color() {
        format!("\x1b[1m{text}{RESET}")
    } else {
        text.to_string()
    }
}

/// Softly blend one color into another across the characters of `text`.
pub fn gradient(text: &str, from: (u8, u8, u8), to: (u8, u8, u8)) -> String {
    if !color() {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    let span = chars.len().saturating_sub(1).max(1) as f32;
    let mut out = String::new();
    for (i, ch) in chars.iter().enumerate() {
        let t = i as f32 / span;
        let mix = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
        out.push_str(&format!(
            "\x1b[38;2;{};{};{}m{ch}",
            mix(from.0, to.0),
            mix(from.1, to.1),
            mix(from.2, to.2)
        ));
    }
    out.push_str(RESET);
    out
}
