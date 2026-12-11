mod card;
mod cli;
mod date;
mod deck;
mod draw;
mod game;
mod output;
mod rng;
mod state;
mod ui;

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let command = match cli::parse(&args) {
        Ok(command) => command,
        Err(message) => {
            output::error(&message);
            cli::print_help();
            return ExitCode::FAILURE;
        }
    };

    if matches!(command, cli::Command::Help) {
        cli::print_help();
        return ExitCode::SUCCESS;
    }

    match run(command) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            output::error(&message);
            ExitCode::FAILURE
        }
    }
}

fn run(command: cli::Command) -> Result<(), String> {
    let today = date::today();

    match command {
        cli::Command::Help => unreachable!(),

        cli::Command::Draw { domains } => {
            let (deck, warnings) = deck::Deck::load();
            output::warnings(&warnings);
            let (mut state, warnings) = state::State::load();
            output::warnings(&warnings);

            let mut rng = rng::Rng::new();
            let Some(card) = draw::pick(&deck, &state, &domains, &mut rng) else {
                output::note("☾ nothing to draw - the deck is resting");
                return Ok(());
            };

            let id = card.id.clone();
            {
                let entry = state.cards.entry(id.clone()).or_default();
                entry.draws += 1;
                entry.last_drawn = Some(today);
                if entry.status == state::Status::Unseen {
                    entry.status = state::Status::Drawn;
                }
            }
            state.player.last_drawn = Some(id);
            state.save().map_err(|err| format!("could not save state: {err}"))?;
            output::card(card, &state);
            Ok(())
        }

        cli::Command::Start { id } => {
            let (deck, warnings) = deck::Deck::load();
            output::warnings(&warnings);
            let card = resolve_card(&deck, &id)?;

            let (mut state, warnings) = state::State::load();
            output::warnings(&warnings);
            {
                let entry = state.cards.entry(card.id.clone()).or_default();
                if !matches!(entry.status, state::Status::Done | state::Status::Mastered) {
                    entry.status = state::Status::Active;
                }
            }
            state.save().map_err(|err| format!("could not save state: {err}"))?;
            output::started(card);
            Ok(())
        }

        cli::Command::Done { id } => {
            let (deck, warnings) = deck::Deck::load();
            output::warnings(&warnings);
            let card = resolve_card(&deck, &id)?;

            let (mut state, warnings) = state::State::load();
            output::warnings(&warnings);
            if let Some(existing) = state.cards.get(&card.id) {
                if matches!(existing.status, state::Status::Done | state::Status::Mastered) {
                    output::note("☾ already done - it'll come back for review");
                    return Ok(());
                }
            }
            let report = game::register_done(&mut state, card, &today, &deck);
            state.save().map_err(|err| format!("could not save state: {err}"))?;
            output::payoff(card, &report, &state);
            Ok(())
        }

        cli::Command::Review => {
            let (deck, warnings) = deck::Deck::load();
            output::warnings(&warnings);
            let (state, warnings) = state::State::load();
            output::warnings(&warnings);
            output::review(&deck, &state);
            Ok(())
        }

        cli::Command::List { domain } => {
            let (deck, warnings) = deck::Deck::load();
            output::warnings(&warnings);
            let (state, warnings) = state::State::load();
            output::warnings(&warnings);
            output::list(&deck, &state, domain);
            Ok(())
        }

        cli::Command::Domains => {
            let (deck, warnings) = deck::Deck::load();
            output::warnings(&warnings);
            output::domains(&deck);
            Ok(())
        }

        cli::Command::Stats => {
            let (deck, warnings) = deck::Deck::load();
            output::warnings(&warnings);
            let (state, warnings) = state::State::load();
            output::warnings(&warnings);
            output::stats(&state, &deck);
            Ok(())
        }

        cli::Command::Check { path } => {
            let text = std::fs::read_to_string(&path)
                .map_err(|err| format!("could not read {}: {err}", path.display()))?;
            let card: card::Card =
                toml::from_str(&text).map_err(|err| format!("could not parse: {err}"))?;
            let issues = card.validate();
            if issues.is_empty() {
                output::note("❀ looks lovely - card is valid");
            } else {
                for issue in issues {
                    output::note(&format!("☾ {issue}"));
                }
            }
            Ok(())
        }
    }
}

/// Accept a full card id (`ai-agent-loop`) or an unambiguous slug (`agent-loop`).
fn resolve_card<'a>(deck: &'a deck::Deck, query: &str) -> Result<&'a card::Card, String> {
    if let Some(card) = deck.get(query) {
        return Ok(card);
    }
    let needle = format!("-{query}");
    let matches: Vec<&card::Card> = deck
        .cards
        .iter()
        .filter(|card| card.id.ends_with(&needle))
        .collect();
    match matches.len() {
        0 => Err(format!("card not found: {query} - try `hippo list`")),
        1 => Ok(matches[0]),
        _ => {
            let ids: Vec<&str> = matches.iter().map(|card| card.id.as_str()).collect();
            Err(format!("`{query}` is ambiguous: {}", ids.join(", ")))
        }
    }
}
