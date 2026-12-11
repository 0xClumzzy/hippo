//! Progression: xp, levels, streaks, achievements.

use crate::card::{Card, Rarity};
use crate::date;
use crate::deck::Deck;
use crate::state::{Player, State, Status};

pub struct DoneReport {
    pub xp_gained: u64,
    pub leveled_up: Option<(u32, u32)>,
    pub achievements: Vec<String>,
    pub streak: u32,
}

/// Total xp needed to reach `level` (level 1 starts at 0).
pub fn xp_to_reach(level: u32) -> u64 {
    if level <= 1 {
        0
    } else {
        (100.0 * ((level - 1) as f64).powf(1.5)).round() as u64
    }
}

pub fn level_for_xp(xp: u64) -> u32 {
    let mut level = 1;
    while level < 100 && xp >= xp_to_reach(level + 1) {
        level += 1;
    }
    level
}

pub fn xp_gain(card: &Card, streak_days: u32) -> u64 {
    let base = card.hours as f64 * 10.0 * card.difficulty as f64 * Rarity::of(card).multiplier();
    let streak_bonus = 1.0 + streak_days.min(5) as f64 * 0.1;
    (base * streak_bonus).round() as u64
}

pub fn register_done(state: &mut State, card: &Card, today: &str, deck: &Deck) -> DoneReport {
    let before = level_for_xp(state.player.xp);
    bump_streak(&mut state.player, today);
    let gained = xp_gain(card, state.player.streak_days);
    state.player.xp += gained;
    let after = level_for_xp(state.player.xp);
    let leveled_up = (after > before).then_some((before, after));

    {
        let entry = state.cards.entry(card.id.clone()).or_default();
        entry.status = Status::Done;
        entry.completed = Some(today.to_string());
        entry.next_review = Some(date::add_days(today, 3));
    }

    let mut achievements = Vec::new();
    unlock(state, "first-card", "first card", &mut achievements);
    if state.player.streak_days >= 5 {
        unlock(state, "streak-5", "5-day streak", &mut achievements);
    }
    if Rarity::of(card) == Rarity::Legendary {
        unlock(state, "legend", "legend", &mut achievements);
    }
    let mut domains: Vec<&str> = Vec::new();
    for (id, card_state) in &state.cards {
        if matches!(card_state.status, Status::Done | Status::Mastered) {
            if let Some(done_card) = deck.get(id) {
                if !domains.contains(&done_card.domain.key()) {
                    domains.push(done_card.domain.key());
                }
            }
        }
    }
    if domains.len() >= 5 {
        unlock(state, "polyglot", "polyglot", &mut achievements);
    }

    DoneReport {
        xp_gained: gained,
        leveled_up,
        achievements,
        streak: state.player.streak_days,
    }
}

fn bump_streak(player: &mut Player, today: &str) {
    match player.last_active.as_deref() {
        Some(last) if last == today => {}
        Some(last) if date::days_between(last, today) == Some(1) => player.streak_days += 1,
        Some(_) => player.streak_days = 1,
        None => player.streak_days = 1,
    }
    player.last_active = Some(today.to_string());
    player.best_streak = player.best_streak.max(player.streak_days);
}

fn unlock(state: &mut State, id: &str, label: &str, out: &mut Vec<String>) {
    if !state.player.achievements.iter().any(|achieved| achieved == id) {
        state.player.achievements.push(id.to_string());
        out.push(label.to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_curve() {
        assert_eq!(xp_to_reach(1), 0);
        assert_eq!(level_for_xp(0), 1);
        assert_eq!(level_for_xp(99), 1);
        assert_eq!(level_for_xp(100), 2);
        assert_eq!(level_for_xp(xp_to_reach(4)), 4);
    }

    #[test]
    fn streak_extends_then_resets() {
        let mut player = Player::default();
        bump_streak(&mut player, "2026-12-10");
        assert_eq!(player.streak_days, 1);
        bump_streak(&mut player, "2026-12-11");
        assert_eq!(player.streak_days, 2);
        bump_streak(&mut player, "2026-12-11");
        assert_eq!(player.streak_days, 2);
        bump_streak(&mut player, "2026-12-15");
        assert_eq!(player.streak_days, 1);
        assert_eq!(player.best_streak, 2);
    }
}
