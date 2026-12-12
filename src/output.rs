//! Terminal output: cards, stats, lists, review.

use crate::card::{Card, Domain, Rarity, DOMAINS};
use crate::date;
use crate::deck::Deck;
use crate::game::{self, DoneReport};
use crate::state::{State, Status};
use crate::ui::{self, bold, dim, glyph, paint, BUTTER, LAVENDER, MINT, PINK};

const WIDTH: usize = 66;

pub fn note(message: &str) {
    println!("  {}", dim(message));
}

pub fn card_note(card_id: &str, note_text: &str) {
    println!();
    println!("  {} notes · {}", paint(glyph::PENCIL, PINK), bold(card_id));
    println!();
    if note_text.trim().is_empty() {
        println!("   {}", dim("no notes yet - `hippo note <id> your note`"));
    } else {
        for line in note_text.trim().lines() {
            println!("   {line}");
        }
    }
    println!();
}

pub fn error(message: &str) {
    eprintln!("  {} {}", paint(glyph::CROSS, ui::RED), message);
}

pub fn render_markdown(deck: &Deck, state: &State) -> String {
    let mut out = String::new();
    out.push_str("# hippo export\n\n");
    out.push_str("Per-card notes and progress.\n\n");

    let mut cards: Vec<&Card> = deck.cards.iter().collect();
    cards.sort_by(|a, b| (a.domain.key(), a.id.clone()).cmp(&(b.domain.key(), b.id.clone())));

    for card in cards {
        let card_state = state.cards.get(&card.id);
        let status = card_state.map(|entry| entry.status).unwrap_or_default();
        let notes = card_state.map(|entry| entry.notes.as_str()).unwrap_or("");

        out.push_str(&format!("## {}\n\n", card.title));
        out.push_str(&format!("- **ID:** `{}`\n", card.id));
        out.push_str(&format!("- **Domain:** {}\n", card.domain.key()));
        if card.boss {
            if let Some(second_domain) = card.second_domain {
                out.push_str(&format!("- **Second domain:** {}\n", second_domain.key()));
            }
            out.push_str("- **Boss:** 8h capstone\n");
        }
        out.push_str(&format!("- **Status:** {}\n", status_label(status)));
        out.push_str(&format!("- **Difficulty:** {}\n", card.difficulty));
        out.push_str(&format!("- **Hours:** {}\n", card.hours));
        out.push_str(&format!(
            "- **Completed:** {}\n",
            card_state
                .and_then(|entry| entry.completed.as_deref())
                .unwrap_or("—")
        ));
        out.push_str(&format!(
            "- **Next review:** {}\n",
            card_state
                .and_then(|entry| entry.next_review.as_deref())
                .unwrap_or("—")
        ));
        let review_interval = card_state
            .map(|entry| entry.review_interval_days)
            .unwrap_or_default();
        if review_interval > 0 {
            out.push_str(&format!("- **Review interval:** {review_interval} days\n"));
        }
        out.push_str(&format!(
            "- **Draws:** {}\n",
            card_state.map(|entry| entry.draws).unwrap_or_default()
        ));
        if let Some(last_drawn) = card_state.and_then(|entry| entry.last_drawn.as_deref()) {
            out.push_str(&format!("- **Last drawn:** {last_drawn}\n"));
        }
        out.push_str("\n### Notes\n\n");
        if notes.trim().is_empty() {
            out.push_str("_No notes._\n\n");
        } else {
            out.push_str(notes.trim());
            out.push_str("\n\n");
        }
    }

    out
}

pub fn markdown(deck: &Deck, state: &State) {
    print!("{}", render_markdown(deck, state));
}

pub fn status_label(status: Status) -> &'static str {
    match status {
        Status::Unseen => "unseen",
        Status::Drawn => "drawn",
        Status::Active => "active",
        Status::Done => "done",
        Status::Mastered => "mastered",
    }
}

pub fn warnings(warnings: &[String]) {
    for warning in warnings {
        note(warning);
    }
}

pub fn warnings_stderr(warnings: &[String]) {
    for warning in warnings {
        eprintln!("  {}", dim(warning));
    }
}

pub fn card(card: &Card, state: &State) {
    println!();
    println!(
        "  {} a cozy lil card just for you",
        paint(glyph::HEART, PINK)
    );
    println!();
    for line in frame(card, state) {
        println!(" {line}");
    }
    println!();

    section(glyph::FLOWER, "objectives");
    for item in &card.objectives {
        println!("   {} {item}", dim(glyph::DOT));
    }
    println!();

    section(glyph::RESOURCE, "resources");
    for resource in &card.resources {
        match &resource.url {
            Some(url) => println!(
                "   {:<6} {:<30} {}",
                paint(resource.kind.label(), LAVENDER),
                resource.title,
                dim(url)
            ),
            None => println!(
                "   {:<6} {}",
                paint(resource.kind.label(), LAVENDER),
                resource.title
            ),
        }
    }
    println!();

    section(glyph::PENCIL, "challenge");
    for line in card.challenge.trim().lines() {
        println!("   {line}");
    }
    println!();

    section(glyph::MOON, "checkpoints");
    for item in &card.checkpoints {
        println!("   {} {item}", paint("?", LAVENDER));
    }
    println!();

    section(glyph::STAR, "mastery");
    for item in &card.mastery {
        println!("   {} {item}", paint(glyph::CHECK, MINT));
    }
    println!();

    let user_notes = state
        .cards
        .get(&card.id)
        .map(|card_state| card_state.notes.as_str())
        .unwrap_or_default();
    if !user_notes.trim().is_empty() {
        section(glyph::PENCIL, "notes");
        for line in user_notes.trim().lines() {
            println!("   {line}");
        }
        println!();
    }

    println!(" {} chill out", paint(glyph::HEART, PINK));
    println!(
        "   {} {:<24} {}",
        dim("hippo start"),
        card.id,
        dim("lock in for a few hours")
    );
    println!(
        "   {} {:<24} {}",
        dim("hippo done "),
        card.id,
        dim("call it when you're ready")
    );
}

fn frame(card: &Card, state: &State) -> Vec<String> {
    let rarity = card.rarity();
    let kind = if card.boss { "boss" } else { rarity.label() };
    let left = format!("─ {} {} ", glyph::HEART, kind);
    let domain_label = match card.second_domain {
        Some(second_domain) if card.boss => {
            format!("{} + {}", card.domain.key(), second_domain.key())
        }
        _ => card.domain.key().to_string(),
    };
    let right = format!(
        " {} · {}h · difficulty {} ",
        domain_label, card.hours, card.difficulty
    );
    let fill = WIDTH.saturating_sub(2 + left.chars().count() + right.chars().count());

    let mut lines = vec![format!(
        "╭{}{}{}╮",
        paint(&left, rarity.color()),
        "─".repeat(fill),
        dim(&right)
    )];
    lines.push(row(""));
    lines.push(row(""));
    lines.push(styled_row(&card.title, bold(&card.title)));
    let hook = truncate(&card.hook, WIDTH - 3);
    lines.push(styled_row(&hook, hook.clone()));
    lines.push(row(""));
    if !card.prereqs.is_empty() {
        let mut visible = String::from("prereq  ");
        let mut styled = String::from("prereq  ");
        for (index, prereq) in card.prereqs.iter().enumerate() {
            if index > 0 {
                visible.push_str(", ");
                styled.push_str(", ");
            }
            visible.push_str(prereq);
            styled.push_str(prereq);
            let done = state.cards.get(prereq).is_some_and(|card_state| {
                matches!(card_state.status, Status::Done | Status::Mastered)
            });
            let mark = if done { glyph::CHECK } else { glyph::MOON };
            visible.push(' ');
            visible.push_str(mark);
            styled.push(' ');
            styled.push_str(&paint(mark, if done { MINT } else { LAVENDER }));
        }
        lines.push(styled_row(&visible, styled));
    }
    lines.push(row(""));
    lines.push(format!("╰{}╯", "─".repeat(WIDTH - 2)));
    lines
}

fn row(text: &str) -> String {
    let padding = WIDTH.saturating_sub(3 + text.chars().count());
    format!("│ {}{}│", text, " ".repeat(padding))
}

fn styled_row(visible: &str, styled: String) -> String {
    let padding = WIDTH.saturating_sub(3 + visible.chars().count());
    format!("│ {}{}│", styled, " ".repeat(padding))
}

fn section(symbol: &str, label: &str) {
    println!(" {} {}", paint(symbol, PINK), bold(label));
}

pub fn payoff(card: &Card, report: &DoneReport, state: &State) {
    println!();
    println!(
        "  {} {} · {}",
        paint(glyph::CHECK, MINT),
        paint("done", MINT),
        bold(&card.title)
    );
    println!(
        "  +{} XP   ({}h · difficulty {} · {} · {}d streak)",
        report.xp_gained,
        card.hours,
        card.difficulty,
        card.rarity().label(),
        report.streak
    );
    println!();

    let xp = state.player.xp;
    let level = game::level_for_xp(xp);
    let floor = game::xp_to_reach(level);
    let ceiling = game::xp_to_reach(level + 1);
    let fraction = if ceiling > floor {
        (xp - floor) as f64 / (ceiling - floor) as f64
    } else {
        1.0
    };
    println!("  {}  {} / {} XP", bar(fraction, 22, PINK), xp, ceiling);

    if let Some((from, to)) = report.leveled_up {
        println!(
            "  {} level up! Lv {} → Lv {} {}",
            paint(glyph::FLOWER, PINK),
            from,
            to,
            paint(glyph::SPARK, BUTTER)
        );
    }
    for achievement in &report.achievements {
        println!(
            "  {} achievement · {}",
            paint(glyph::STAR, PINK),
            achievement
        );
    }

    println!();
    println!(
        "  small wins count twin. {}",
        paint(glyph::HEART, PINK)
    );
}

pub fn stats(state: &State, deck: &Deck) {
    let xp = state.player.xp;
    let level = game::level_for_xp(xp);
    let floor = game::xp_to_reach(level);
    let ceiling = game::xp_to_reach(level + 1);
    let fraction = if ceiling > floor {
        (xp - floor) as f64 / (ceiling - floor) as f64
    } else {
        1.0
    };
    let done = state
        .cards
        .values()
        .filter(|card_state| matches!(card_state.status, Status::Done | Status::Mastered))
        .count();
    let mastered = state
        .cards
        .values()
        .filter(|card_state| card_state.status == Status::Mastered)
        .count();

    println!();
    println!("  you · Lv {} {}", level, paint(glyph::FLOWER, PINK));
    println!("  {}  {} / {} XP", bar(fraction, 22, PINK), xp, ceiling);
    println!();
    println!(
        "  {} streak {}d (best {})      {} done · {} mastered · {} in deck",
        paint(glyph::HEART_FILLED, PINK),
        state.player.streak_days,
        state.player.best_streak,
        done,
        mastered,
        deck.cards.len()
    );
    println!();

    println!("  {}", dim("domains"));
    for domain in DOMAINS {
        let total = deck.cards.iter().filter(|card| card.domain == domain).count();
        if total == 0 {
            continue;
        }
        let completed = deck
            .cards
            .iter()
            .filter(|card| {
                card.domain == domain
                    && state.cards.get(&card.id).is_some_and(|card_state| {
                        matches!(card_state.status, Status::Done | Status::Mastered)
                    })
            })
            .count();
        let domain_fraction = completed as f64 / total as f64;
        println!(
            "    {:<10} {}  {}/{}",
            domain.key(),
            bar(domain_fraction, 8, MINT),
            completed,
            total
        );
    }
    println!();

    let mut counts = [0usize; 4];
    for card in &deck.cards {
        let index = match Rarity::of(card) {
            Rarity::Common => 0,
            Rarity::Rare => 1,
            Rarity::Epic => 2,
            Rarity::Legendary => 3,
        };
        counts[index] += 1;
    }
    println!("  {}", dim("rarity"));
    println!(
        "    common {} · rare {} · epic {} · legendary {}",
        counts[0], counts[1], counts[2], counts[3]
    );
    println!();

    println!("  {}", dim("achievements"));
    let mut line = String::from("   ");
    for (id, label) in [
        ("first-card", "first card"),
        ("polyglot", "polyglot"),
        ("streak-5", "5-day streak"),
        ("legend", "legend"),
    ] {
        let unlocked = state.player.achievements.iter().any(|achieved| achieved == id);
        let symbol = if unlocked {
            paint(glyph::STAR, PINK)
        } else {
            dim(glyph::STAR_OPEN)
        };
        line.push_str(&format!(" {symbol} {label}  "));
    }
    println!("{}", line.trim_end());
    println!();
    println!(
        "  {} soft progress is still progress",
        paint(glyph::FLOWER, PINK)
    );
}

pub fn domains(deck: &Deck) {
    println!();
    println!("  {} {}", paint(glyph::FLOWER, PINK), bold("domains"));
    println!();
    for domain in DOMAINS {
        let count = deck
            .cards
            .iter()
            .filter(|card| card.domain == domain)
            .count();
        let count_label = if count == 0 {
            dim("empty")
        } else {
            format!("{count} cards")
        };
        println!(
            "    {:<10} {}",
            paint(domain.key(), domain.color()),
            count_label
        );
    }
    println!();
    println!("  {}", dim("filter with: hippo --domain <key>"));
}

pub fn search(
    deck: &Deck,
    state: &State,
    query: &str,
    domain: Option<Domain>,
    status: Option<&str>,
    difficulty: Option<u8>,
) {
    let needle = query.trim().to_lowercase();
    let terms: Vec<&str> = needle.split_whitespace().collect();
    let mut cards: Vec<&Card> = deck
        .cards
        .iter()
        .filter(|card| domain.is_none_or(|filter| card.domain == filter))
        .filter(|card| difficulty.is_none_or(|filter| card.difficulty == filter))
        .filter(|card| {
            let card_state = state.cards.get(&card.id);
            let card_status = card_state.map(|entry| entry.status).unwrap_or_default();
            status.is_none_or(|filter| status_label(card_status) == filter)
        })
        .filter(|card| {
            if terms.is_empty() {
                return true;
            }
            let haystack = search_text(card);
            terms.iter().all(|term| haystack.contains(term))
        })
        .collect();
    cards.sort_by_key(|card| (card.domain.key(), card.id.clone()));

    println!();
    let noun = if cards.len() == 1 { "card" } else { "cards" };
    println!("  {} · {} {noun}", paint("search", LAVENDER), cards.len());
    if !query.trim().is_empty() {
        println!("  {}", dim(&format!("query: {}", query.trim())));
    }
    println!();

    for card in cards {
        let card_state = state.cards.get(&card.id).map(|entry| entry.status);
        let (marker, color) = match card_state {
            Some(Status::Done) => ("[done]", MINT),
            Some(Status::Mastered) => ("[master]", MINT),
            Some(Status::Active) => ("[active]", BUTTER),
            Some(Status::Drawn) => ("[seen]", LAVENDER),
            _ => ("[ ]", (150, 150, 160)),
        };
        let rarity = card.rarity();
        println!(
            "  {} {:<24} {:<32} {:>2}h  {}",
            paint(&format!("{marker:<8}"), color),
            card.id,
            truncate(&card.title, 32),
            card.hours,
            paint(rarity.label(), rarity.color())
        );
    }
}

fn search_text(card: &Card) -> String {
    let mut text = format!(
        "{} {} {} {} {}",
        card.id,
        card.title,
        card.domain.key(),
        card.hook,
        card.challenge
    );
    if card.boss {
        text.push_str(" boss capstone");
    }
    if let Some(second_domain) = card.second_domain {
        text.push(' ');
        text.push_str(second_domain.key());
    }
    for objective in &card.objectives {
        text.push(' ');
        text.push_str(objective);
    }
    for checkpoint in &card.checkpoints {
        text.push(' ');
        text.push_str(checkpoint);
    }
    for mastery in &card.mastery {
        text.push(' ');
        text.push_str(mastery);
    }
    for resource in &card.resources {
        text.push(' ');
        text.push_str(&resource.title);
        if let Some(url) = &resource.url {
            text.push(' ');
            text.push_str(url);
        }
    }
    text.to_lowercase()
}

pub fn list(deck: &Deck, state: &State, domain: Option<Domain>) {
    let mut cards: Vec<&Card> = deck
        .cards
        .iter()
        .filter(|card| domain.is_none_or(|filter| card.domain == filter))
        .collect();
    cards.sort_by_key(|card| (card.domain.key(), card.id.clone()));

    println!();
    let label = domain.map_or("all", |filter| filter.key());
    let label_color = domain.map_or(LAVENDER, |filter| filter.color());
    println!("  {} · {} cards", paint(label, label_color), cards.len());
    println!();

    for card in cards {
        let status = state.cards.get(&card.id).map(|card_state| card_state.status);
        let (marker, color) = match status {
            Some(Status::Done) => ("[done]", MINT),
            Some(Status::Mastered) => ("[master]", MINT),
            Some(Status::Active) => ("[active]", BUTTER),
            Some(Status::Drawn) => ("[seen]", LAVENDER),
            _ => ("[ ]", (150, 150, 160)),
        };
        let rarity = card.rarity();
        println!(
            "  {} {:<24} {:<32} {:>2}h  {}",
            paint(&format!("{marker:<8}"), color),
            card.id,
            truncate(&card.title, 32),
            card.hours,
            paint(rarity.label(), rarity.color())
        );
    }
}

pub fn review(deck: &Deck, state: &State) {
    let today = date::today();
    let mut due: Vec<(&Card, String)> = deck
        .cards
        .iter()
        .filter_map(|card| {
            let card_state = state.cards.get(&card.id)?;
            let next = card_state.next_review.clone()?;
            if next.as_str() <= today.as_str() {
                Some((card, next))
            } else {
                None
            }
        })
        .collect();
    due.sort_by(|a, b| a.1.cmp(&b.1));

    println!();
    if due.is_empty() {
        println!(
            "  {} nothing due · deck's chilling",
            paint(glyph::MOON, LAVENDER)
        );
        println!();
        println!("  draw another? {} · {}", dim("[d]"), dim("[q]"));
        return;
    }

    let noun = if due.len() == 1 { "card" } else { "cards" };
    println!(
        "  {} {} {} due - quick lil refresh",
        paint(glyph::FLOWER, PINK),
        due.len(),
        noun
    );
    println!();
    for (card, next) in due {
        println!(
            "  {} {:<20} {:<34} {}",
            dim(&format!("[{next}]")),
            card.id,
            truncate(&card.title, 34),
            dim("15m review")
        );
    }
    println!();
    println!("  {} hippo start <id>   begin review", dim(glyph::HEART));
}

pub fn started(card: &Card) {
    println!();
    println!(
        "  {} session started · {}",
        paint(glyph::HEART, PINK),
        bold(&card.title)
    );
    println!(
        "  {}h · difficulty {} · {}",
        card.hours,
        card.difficulty,
        card.domain.key()
    );
    println!();
    println!(
        "  take your time - {}h is a promise to yourself, not a deadline.",
        card.hours
    );
    println!("  when it's done: {} {}", dim("hippo done"), card.id);
}

pub(crate) fn bar(fraction: f64, width: usize, color: (u8, u8, u8)) -> String {
    let fraction = fraction.clamp(0.0, 1.0);
    let filled = ((fraction * width as f64).round() as usize).min(width);
    format!(
        "{}{}",
        paint(&"▓".repeat(filled), color),
        dim(&"░".repeat(width - filled))
    )
}

pub(crate) fn truncate(text: &str, width: usize) -> String {
    if text.chars().count() <= width {
        text.to_string()
    } else {
        let mut out: String = text.chars().take(width.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card::{Domain, Resource, ResourceKind};

    fn sample_card() -> Card {
        Card {
            id: "ai-export".to_string(),
            title: "Export this card".to_string(),
            domain: Domain::Ai,
            difficulty: 3,
            hours: 4,
            hook: "Export.".to_string(),
            prereqs: Vec::new(),
            objectives: vec!["Keep notes".to_string()],
            resources: vec![Resource {
                kind: ResourceKind::Read,
                title: "Read".to_string(),
                url: None,
            }],
            challenge: "Build.".to_string(),
            checkpoints: vec!["Check".to_string()],
            mastery: vec!["Master".to_string()],
            boss: false,
            second_domain: None,
        }
    }

    #[test]
    fn markdown_export_includes_progress_and_notes() {
        let card = sample_card();
        let card_id = card.id.clone();
        let deck = Deck { cards: vec![card] };
        let mut state = State::default();
        let card_state = crate::state::CardState {
            status: Status::Done,
            completed: Some("2026-12-12".to_string()),
            next_review: Some("2026-12-15".to_string()),
            review_interval_days: 3,
            draws: 2,
            notes: "A **markdown** note.".to_string(),
            ..Default::default()
        };
        state.cards.insert(card_id, card_state);

        let markdown = render_markdown(&deck, &state);
        assert!(markdown.contains("# hippo export"));
        assert!(markdown.contains("## Export this card"));
        assert!(markdown.contains("- **Status:** done"));
        assert!(markdown.contains("- **Completed:** 2026-12-12"));
        assert!(markdown.contains("- **Next review:** 2026-12-15"));
        assert!(markdown.contains("- **Review interval:** 3 days"));
        assert!(markdown.contains("- **Draws:** 2"));
        assert!(markdown.contains("A **markdown** note."));
    }
}
