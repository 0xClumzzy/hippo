//! Weighted card selection.

use crate::card::{Card, Domain, Rarity};
use crate::deck::Deck;
use crate::rng::Rng;
use crate::state::{State, Status};

pub fn pick<'a>(
    deck: &'a Deck,
    state: &State,
    domains: &[Domain],
    rng: &mut Rng,
) -> Option<&'a Card> {
    let mut pool: Vec<&Card> = deck
        .cards
        .iter()
        .filter(|card| {
            if !domains.is_empty() && !domains.contains(&card.domain) {
                return false;
            }
            match state.cards.get(&card.id) {
                None => true,
                Some(card_state) => !matches!(
                    card_state.status,
                    Status::Done | Status::Mastered | Status::Active
                ),
            }
        })
        .collect();

    // Prefer cards whose prerequisites are done, but never dead-end the deck.
    let ready: Vec<&Card> = pool
        .iter()
        .copied()
        .filter(|card| prereqs_done(card, state))
        .collect();
    if !ready.is_empty() {
        pool = ready;
    }

    // No repeat twice in a row, unless it's the only card left.
    if pool.len() > 1 {
        if let Some(last) = &state.player.last_drawn {
            pool.retain(|card| &card.id != last);
        }
    }

    if pool.is_empty() {
        return None;
    }

    let weights: Vec<f64> = pool
        .iter()
        .map(|card| Rarity::of(card).weight())
        .collect();
    let index = rng.weighted_index(&weights)?;
    Some(pool[index])
}

fn prereqs_done(card: &Card, state: &State) -> bool {
    card.prereqs.iter().all(|id| {
        state
            .cards
            .get(id)
            .is_some_and(|card_state| matches!(card_state.status, Status::Done | Status::Mastered))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::CardState;

    fn card(id: &str, domain: Domain) -> Card {
        Card {
            id: id.to_string(),
            title: id.to_string(),
            domain,
            difficulty: 3,
            hours: 6,
            hook: String::new(),
            prereqs: Vec::new(),
            objectives: Vec::new(),
            resources: Vec::new(),
            challenge: String::new(),
            checkpoints: Vec::new(),
            mastery: Vec::new(),
            boss: false,
            second_domain: None,
        }
    }

    #[test]
    fn skips_done_and_active_cards() {
        let deck = Deck {
            cards: vec![card("ai-one", Domain::Ai), card("ai-two", Domain::Ai)],
        };
        let mut state = State::default();
        state.cards.insert(
            "ai-one".into(),
            CardState {
                status: Status::Done,
                ..Default::default()
            },
        );
        state.cards.insert(
            "ai-two".into(),
            CardState {
                status: Status::Active,
                ..Default::default()
            },
        );
        let mut rng = Rng::seeded(1);
        assert!(pick(&deck, &state, &[], &mut rng).is_none());
    }

    #[test]
    fn avoids_the_last_draw_when_possible() {
        let deck = Deck {
            cards: vec![card("ai-one", Domain::Ai), card("ai-two", Domain::Ai)],
        };
        let mut state = State::default();
        state.player.last_drawn = Some("ai-one".into());
        let mut rng = Rng::seeded(1);
        for _ in 0..20 {
            let picked = pick(&deck, &state, &[], &mut rng).unwrap();
            assert_eq!(picked.id, "ai-two");
        }
    }

    #[test]
    fn no_domain_filter_draws_from_any_domain() {
        let deck = Deck {
            cards: vec![card("ai-one", Domain::Ai), card("cyber-one", Domain::Cyber)],
        };
        let state = State::default();
        let mut picked_domains = Vec::new();

        for seed in 0..32 {
            let mut rng = Rng::seeded(seed);
            let picked = pick(&deck, &state, &[], &mut rng).unwrap();
            if !picked_domains.contains(&picked.domain) {
                picked_domains.push(picked.domain);
            }
        }

        assert!(picked_domains.contains(&Domain::Ai));
        assert!(picked_domains.contains(&Domain::Cyber));
    }

    #[test]
    fn respects_domain_filters() {
        let deck = Deck {
            cards: vec![card("ai-one", Domain::Ai), card("cyber-one", Domain::Cyber)],
        };
        let state = State::default();
        let mut rng = Rng::seeded(1);
        for _ in 0..20 {
            let picked = pick(&deck, &state, &[Domain::Cyber], &mut rng).unwrap();
            assert_eq!(picked.id, "cyber-one");
        }
    }
}
