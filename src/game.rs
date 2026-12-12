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

pub const FIRST_REVIEW_DAYS: u32 = 3;
pub const REVIEW_XP_FRACTION: f64 = 0.35;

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
    scaled_xp_gain(card, streak_days, 1.0)
}

pub fn review_xp_gain(card: &Card, streak_days: u32) -> u64 {
    scaled_xp_gain(card, streak_days, REVIEW_XP_FRACTION)
}

fn scaled_xp_gain(card: &Card, streak_days: u32, multiplier: f64) -> u64 {
    let base = card.hours as f64 * 10.0 * card.difficulty as f64 * Rarity::of(card).multiplier();
    let streak_bonus = 1.0 + streak_days.min(5) as f64 * 0.1;
    (base * streak_bonus * multiplier).round() as u64
}

fn next_review_interval_days(current: u32) -> u32 {
    let current = if current == 0 {
        FIRST_REVIEW_DAYS
    } else {
        current
    };
    match current {
        3 => 7,
        7 => 21,
        21 => 60,
        _ => 60,
    }
}

pub fn register_done(state: &mut State, card: &Card, today: &str, deck: &Deck) -> DoneReport {
    let before = level_for_xp(state.player.xp);
    let existing = state.cards.get(&card.id);
    let was_completed = matches!(
        existing.map(|card_state| card_state.status),
        Some(Status::Done | Status::Mastered)
    );
    let previous_review_interval = existing
        .map(|card_state| card_state.review_interval_days)
        .unwrap_or_default();

    bump_streak(&mut state.player, today);
    let gained = if was_completed {
        review_xp_gain(card, state.player.streak_days)
    } else {
        xp_gain(card, state.player.streak_days)
    };
    state.player.xp += gained;
    let after = level_for_xp(state.player.xp);
    let leveled_up = (after > before).then_some((before, after));

    {
        let entry = state.cards.entry(card.id.clone()).or_default();
        if was_completed {
            let interval = next_review_interval_days(previous_review_interval);
            entry.review_interval_days = interval;
            entry.next_review = Some(date::add_days(today, interval.into()));
        } else {
            entry.status = Status::Done;
            entry.completed = Some(today.to_string());
            entry.review_interval_days = FIRST_REVIEW_DAYS;
            entry.next_review = Some(date::add_days(today, FIRST_REVIEW_DAYS.into()));
        }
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
    use crate::card::{Domain, Resource, ResourceKind};

    fn sample_card() -> Card {
        Card {
            id: "ai-review".to_string(),
            title: "Review me".to_string(),
            domain: Domain::Ai,
            difficulty: 3,
            hours: 6,
            hook: "Remember.".to_string(),
            prereqs: Vec::new(),
            objectives: vec!["Recall".to_string()],
            resources: vec![Resource {
                kind: ResourceKind::Read,
                title: "Notes".to_string(),
                url: None,
            }],
            challenge: "Build.".to_string(),
            checkpoints: vec!["Check".to_string()],
            mastery: vec!["Mastery".to_string()],
            boss: false,
            second_domain: None,
        }
    }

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

    #[test]
    fn reviews_advance_3_7_21_60_day_intervals() {
        let card = sample_card();
        let deck = Deck { cards: vec![] };
        let mut state = State::default();
        let card_id = card.id.clone();

        let first = register_done(&mut state, &card, "2026-12-10", &deck);
        assert_eq!(first.xp_gained, xp_gain(&card, state.player.streak_days));
        let card_state = &state.cards[&card_id];
        assert_eq!(card_state.review_interval_days, 3);
        assert_eq!(card_state.next_review.as_deref(), Some("2026-12-13"));
        assert_eq!(card_state.completed.as_deref(), Some("2026-12-10"));

        register_done(&mut state, &card, "2026-12-13", &deck);
        let card_state = &state.cards[&card_id];
        assert_eq!(card_state.review_interval_days, 7);
        assert_eq!(card_state.next_review.as_deref(), Some("2026-12-20"));
        assert_eq!(card_state.completed.as_deref(), Some("2026-12-10"));

        register_done(&mut state, &card, "2026-12-20", &deck);
        let card_state = &state.cards[&card_id];
        assert_eq!(card_state.review_interval_days, 21);
        assert_eq!(card_state.next_review.as_deref(), Some("2027-01-10"));

        register_done(&mut state, &card, "2027-01-10", &deck);
        let card_state = &state.cards[&card_id];
        assert_eq!(card_state.review_interval_days, 60);
        assert_eq!(card_state.next_review.as_deref(), Some("2027-03-11"));

        register_done(&mut state, &card, "2027-03-11", &deck);
        let card_state = &state.cards[&card_id];
        assert_eq!(card_state.review_interval_days, 60);
        assert_eq!(card_state.next_review.as_deref(), Some("2027-05-10"));
    }

    #[test]
    fn reviews_give_reduced_xp_and_keep_progress_and_notes() {
        let card = sample_card();
        let deck = Deck { cards: vec![] };
        let mut state = State::default();
        let card_id = card.id.clone();

        let first = register_done(&mut state, &card, "2026-12-10", &deck);
        {
            let card_state = state.cards.get_mut(&card_id).unwrap();
            card_state.notes = "keep this note".to_string();
            card_state.status = Status::Mastered;
        }

        let review = register_done(&mut state, &card, "2026-12-13", &deck);
        assert!(review.xp_gained > 0);
        assert!(review.xp_gained < first.xp_gained);
        let card_state = &state.cards[&card_id];
        assert_eq!(card_state.status, Status::Mastered);
        assert_eq!(card_state.notes, "keep this note");
        assert_eq!(card_state.completed.as_deref(), Some("2026-12-10"));
    }
}
