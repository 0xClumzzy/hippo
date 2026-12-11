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

pub fn error(message: &str) {
    eprintln!("  {} {}", paint(glyph::CROSS, ui::RED), message);
}

pub fn warnings(warnings: &[String]) {
    for warning in warnings {
        note(warning);
    }
}

pub fn card(card: &Card, state: &State) {
    println!();
    println!(
        "  {} something warm first. here's your card.",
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

    println!(" {} go at your own pace", paint(glyph::HEART, PINK));
    println!(
        "   {} {:<24} {}",
        dim("hippo start"),
        card.id,
        dim("begin a session")
    );
    println!(
        "   {} {:<24} {}",
        dim("hippo done "),
        card.id,
        dim("mark complete")
    );
}

fn frame(card: &Card, state: &State) -> Vec<String> {
    let rarity = card.rarity();
    let left = format!("─ {} {} ", glyph::HEART, rarity.label());
    let right = format!(
        " {} · {}h · difficulty {} ",
        card.domain.key(),
        card.hours,
        card.difficulty
    );
    let fill = WIDTH.saturating_sub(2 + left.chars().count() + right.chars().count());

    let mut lines = vec![format!(
        "╭{}{}{}╮",
        paint(&left, rarity.color()),
        "─".repeat(fill),
        dim(&right)
    )];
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
        "  you're becoming dangerous. in a nice way. {}",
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

pub fn list(deck: &Deck, state: &State, domain: Option<Domain>) {
    let mut cards: Vec<&Card> = deck
        .cards
        .iter()
        .filter(|card| domain.map_or(true, |filter| card.domain == filter))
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
            "  {} nothing due - the deck is resting",
            paint(glyph::MOON, LAVENDER)
        );
        println!();
        println!("  draw another? {} · {}", dim("[d]"), dim("[q]"));
        return;
    }

    let noun = if due.len() == 1 { "card" } else { "cards" };
    println!(
        "  {} {} {} due - a little refresh",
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

fn bar(fraction: f64, width: usize, color: (u8, u8, u8)) -> String {
    let fraction = fraction.clamp(0.0, 1.0);
    let filled = ((fraction * width as f64).round() as usize).min(width);
    format!(
        "{}{}",
        paint(&"▓".repeat(filled), color),
        dim(&"░".repeat(width - filled))
    )
}

fn truncate(text: &str, width: usize) -> String {
    if text.chars().count() <= width {
        text.to_string()
    } else {
        let mut out: String = text.chars().take(width.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}
