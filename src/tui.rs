//! The cozy full-screen interface: crossterm for input, hand-drawn output.

use std::io::{self, Write};

use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyEvent, KeyEventKind},
    execute, queue,
    style::Print,
    terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};

use crate::card::{Card, DOMAINS};
use crate::date;
use crate::deck::Deck;
use crate::draw;
use crate::game;
use crate::output;
use crate::rng::Rng;
use crate::state::{State, Status};
use crate::ui::{bold, dim, glyph, gradient, paint, BUTTER, LAVENDER, MINT, PINK};

enum Screen {
    Home,
    Card,
    Deck,
    Stats,
}

struct App {
    deck: Deck,
    state: State,
    screen: Screen,
    current: Option<Card>,
    scroll: u16,
    selection: usize,
    message: Option<String>,
    rng: Rng,
    today: String,
}

pub fn run() -> Result<(), String> {
    let (deck, deck_warnings) = Deck::load();
    let (state, state_warnings) = State::load();
    let mut warnings = deck_warnings;
    warnings.extend(state_warnings);

    let mut app = App {
        deck,
        state,
        screen: Screen::Home,
        current: None,
        scroll: 0,
        selection: 0,
        message: (!warnings.is_empty()).then(|| warnings.join(" · ")),
        rng: Rng::new(),
        today: date::today(),
    };

    if let Some((id, _)) = app
        .state
        .cards
        .iter()
        .find(|(_, card_state)| card_state.status == Status::Active)
    {
        app.current = app.deck.get(id).cloned();
    }

    terminal::enable_raw_mode().map_err(|err| format!("could not enter raw mode: {err}"))?;
    let mut out = io::stdout();
    execute!(out, EnterAlternateScreen, cursor::Hide)
        .map_err(|err| format!("could not enter the alternate screen: {err}"))?;

    let result = app.event_loop(&mut out);

    let _ = execute!(out, LeaveAlternateScreen, cursor::Show);
    let _ = terminal::disable_raw_mode();
    result.map_err(|err| format!("tui error: {err}"))
}

impl App {
    fn event_loop(&mut self, out: &mut impl Write) -> io::Result<()> {
        loop {
            self.render(out)?;
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }
                if !self.handle(key) {
                    return Ok(());
                }
            }
        }
    }

    fn handle(&mut self, key: KeyEvent) -> bool {
        match self.screen {
            Screen::Home => match key.code {
                KeyCode::Char('q') => return false,
                KeyCode::Char('d') => self.draw_card(),
                KeyCode::Enter => self.toggle_session(),
                KeyCode::Char('l') => {
                    self.screen = Screen::Deck;
                    self.selection = 0;
                }
                KeyCode::Char('s') => self.screen = Screen::Stats,
                _ => {}
            },
            Screen::Card => match key.code {
                KeyCode::Esc => self.screen = Screen::Home,
                KeyCode::Char('q') => return false,
                KeyCode::Char('j') | KeyCode::Down => self.scroll = self.scroll.saturating_add(1),
                KeyCode::Char('k') | KeyCode::Up => self.scroll = self.scroll.saturating_sub(1),
                KeyCode::Enter => self.toggle_session(),
                _ => {}
            },
            Screen::Deck => match key.code {
                KeyCode::Esc => self.screen = Screen::Home,
                KeyCode::Char('q') => return false,
                KeyCode::Char('j') | KeyCode::Down => {
                    let max = self.deck.cards.len().saturating_sub(1);
                    self.selection = (self.selection + 1).min(max);
                }
                KeyCode::Char('k') | KeyCode::Up => {
                    self.selection = self.selection.saturating_sub(1);
                }
                KeyCode::Enter => {
                    if let Some(card) = self.deck.cards.get(self.selection) {
                        self.current = Some(card.clone());
                        self.scroll = 0;
                        self.screen = Screen::Card;
                    }
                }
                _ => {}
            },
            Screen::Stats => match key.code {
                KeyCode::Esc | KeyCode::Char('s') => self.screen = Screen::Home,
                KeyCode::Char('q') => return false,
                _ => {}
            },
        }
        true
    }

    fn draw_card(&mut self) {
        match draw::pick(&self.deck, &self.state, &[], &mut self.rng) {
            Some(card) => {
                let card = card.clone();
                let id = card.id.clone();
                {
                    let entry = self.state.cards.entry(id.clone()).or_default();
                    entry.draws += 1;
                    entry.last_drawn = Some(self.today.clone());
                    if entry.status == Status::Unseen {
                        entry.status = Status::Drawn;
                    }
                }
                self.state.player.last_drawn = Some(id);
                let _ = self.state.save();
                self.current = Some(card);
                self.scroll = 0;
                self.message = None;
            }
            None => {
                self.message = Some("☾ nothing to draw - the deck is resting".to_string());
            }
        }
    }

    fn toggle_session(&mut self) {
        let Some(card) = self.current.clone() else {
            return;
        };
        let status = self
            .state
            .cards
            .get(&card.id)
            .map(|card_state| card_state.status)
            .unwrap_or_default();

        match status {
            Status::Active | Status::Done | Status::Mastered => {
                let report = game::register_done(&mut self.state, &card, &self.today, &self.deck);
                let _ = self.state.save();
                let mut message = format!("✓ done · +{} XP", report.xp_gained);
                if let Some((from, to)) = report.leveled_up {
                    message.push_str(&format!(" · level up! Lv {from} → Lv {to}"));
                }
                for achievement in report.achievements {
                    message.push_str(&format!(" · ★ {achievement}"));
                }
                self.message = Some(message);
                self.screen = Screen::Home;
                self.current = None;
            }
            _ => {
                {
                    let entry = self.state.cards.entry(card.id.clone()).or_default();
                    entry.status = Status::Active;
                }
                let _ = self.state.save();
                self.message = Some(format!(
                    "♡ session started · {}h · take your time",
                    card.hours
                ));
            }
        }
    }

    // ------------------------------------------------------------------ render

    fn render(&self, out: &mut impl Write) -> io::Result<()> {
        let (cols, rows) = terminal::size().unwrap_or((80, 24));
        let width = cols as usize;
        let height = rows as usize;
        let lines = match self.screen {
            Screen::Home => self.home(width, height),
            Screen::Card => self.card_view(width, height),
            Screen::Deck => self.deck_view(width, height),
            Screen::Stats => self.stats_view(width, height),
        };

        queue!(out, cursor::MoveTo(0, 0))?;
        for row in 0..height {
            let line = lines.get(row).map(String::as_str).unwrap_or("");
            queue!(
                out,
                Print(clip(line, width)),
                Clear(ClearType::UntilNewLine)
            )?;
            if row + 1 < height {
                queue!(out, Print("\r\n"))?;
            }
        }
        out.flush()
    }

    fn home(&self, width: usize, height: usize) -> Vec<String> {
        let mut lines = Vec::new();
        lines.push(String::new());
        lines.push(self.header(width));
        lines.push(self.status_bar());
        lines.push(String::new());

        if let Some(card) = &self.current {
            let box_width = width.saturating_sub(12).min(56);
            for (index, line) in hero_box(card, box_width).iter().enumerate() {
                if index == 0 {
                    lines.push(format!("   {} {line}", paint(glyph::SPARK, BUTTER)));
                } else {
                    lines.push(format!("     {line}"));
                }
            }
            lines.push(String::new());
            for line in wrap(&format!("\"{}\"", card.hook), width.saturating_sub(8)) {
                lines.push(format!("    {}", dim(&line)));
            }
        } else {
            lines.push(format!(
                "    {}",
                dim("no card in hand - press d to draw one")
            ));
        }

        if let Some(message) = &self.message {
            lines.push(String::new());
            lines.push(format!("  {message}"));
        }

        while lines.len() + 2 < height {
            lines.push(String::new());
        }
        lines.push(String::new());
        lines.push(footer_keys(&[
            ("d", "draw"),
            ("↵", "start/done"),
            ("l", "deck"),
            ("s", "stats"),
            ("q", "quit"),
        ]));
        lines
    }

    fn card_view(&self, width: usize, height: usize) -> Vec<String> {
        let mut lines = Vec::new();
        lines.push(String::new());
        lines.push(self.header(width));
        lines.push(String::new());

        let Some(card) = &self.current else {
            lines.push(format!("  {}", dim("no card selected")));
            return lines;
        };

        let rarity = card.rarity();
        let mut content: Vec<String> = Vec::new();
        content.push(format!(
            " {} {}",
            paint(glyph::HEART, rarity.color()),
            bold(&card.title)
        ));
        content.push(format!(
            "   {}",
            dim(&format!(
                "{} · {}h · difficulty {} · {}",
                card.domain.key(),
                card.hours,
                card.difficulty,
                rarity.label()
            ))
        ));
        content.push(String::new());
        for line in wrap(&card.hook, width.saturating_sub(6)) {
            content.push(format!(" {}", dim(&line)));
        }

        content.push(String::new());
        content.push(format!(
            " {} {}",
            paint(glyph::FLOWER, PINK),
            bold("objectives")
        ));
        for item in &card.objectives {
            content.push(format!("   {} {item}", dim(glyph::DOT)));
        }

        content.push(String::new());
        content.push(format!(
            " {} {}",
            paint(glyph::RESOURCE, PINK),
            bold("resources")
        ));
        for resource in &card.resources {
            let url = resource.url.as_deref().unwrap_or("");
            content.push(format!(
                "   {:<6} {} {}",
                paint(resource.kind.label(), LAVENDER),
                resource.title,
                dim(url)
            ));
        }

        content.push(String::new());
        content.push(format!(
            " {} {}",
            paint(glyph::PENCIL, PINK),
            bold("challenge")
        ));
        for line in wrap(card.challenge.trim(), width.saturating_sub(6)) {
            content.push(format!("   {line}"));
        }

        content.push(String::new());
        content.push(format!(
            " {} {}",
            paint(glyph::MOON, PINK),
            bold("checkpoints")
        ));
        for item in &card.checkpoints {
            content.push(format!("   {} {item}", paint("?", LAVENDER)));
        }

        content.push(String::new());
        content.push(format!(" {} {}", paint(glyph::STAR, PINK), bold("mastery")));
        for item in &card.mastery {
            content.push(format!("   {} {item}", paint(glyph::CHECK, MINT)));
        }
        content.push(String::new());

        let viewport = height.saturating_sub(5);
        let start = (self.scroll as usize).min(content.len().saturating_sub(1));
        for line in content.iter().skip(start).take(viewport) {
            lines.push(line.clone());
        }

        while lines.len() + 2 < height {
            lines.push(String::new());
        }
        lines.push(String::new());
        lines.push(footer_keys(&[
            ("j/k", "scroll"),
            ("↵", "start/done"),
            ("esc", "back"),
            ("q", "quit"),
        ]));
        lines
    }

    fn deck_view(&self, width: usize, height: usize) -> Vec<String> {
        let mut lines = Vec::new();
        lines.push(String::new());
        lines.push(self.header(width));
        lines.push(format!(
            " deck {} {} cards",
            dim(glyph::DOT),
            self.deck.cards.len()
        ));
        lines.push(String::new());

        let viewport = height.saturating_sub(6);
        let offset = self.selection.saturating_sub(viewport.saturating_sub(1));
        for (index, card) in self
            .deck
            .cards
            .iter()
            .enumerate()
            .skip(offset)
            .take(viewport)
        {
            let marker = if index == self.selection {
                paint("▸", PINK)
            } else {
                " ".to_string()
            };
            let status = self.state.cards.get(&card.id).map(|cs| cs.status);
            let (label, color) = match status {
                Some(Status::Done) => ("[done]", MINT),
                Some(Status::Mastered) => ("[master]", MINT),
                Some(Status::Active) => ("[active]", BUTTER),
                Some(Status::Drawn) => ("[seen]", LAVENDER),
                _ => ("[ ]", (150, 150, 160)),
            };
            let rarity = card.rarity();
            lines.push(format!(
                " {} {} {:<24} {:<28} {:>2}h {}",
                marker,
                paint(&format!("{label:<8}"), color),
                card.id,
                output::truncate(&card.title, 28),
                card.hours,
                paint(rarity.label(), rarity.color())
            ));
        }

        while lines.len() + 2 < height {
            lines.push(String::new());
        }
        lines.push(String::new());
        lines.push(footer_keys(&[
            ("j/k", "move"),
            ("↵", "open"),
            ("esc", "back"),
            ("q", "quit"),
        ]));
        lines
    }

    fn stats_view(&self, width: usize, height: usize) -> Vec<String> {
        let mut lines = Vec::new();
        lines.push(String::new());
        lines.push(self.header(width));
        lines.push(String::new());
        lines.push(format!(" {}", bold("stats")));
        lines.push(String::new());

        let xp = self.state.player.xp;
        let level = game::level_for_xp(xp);
        let floor = game::xp_to_reach(level);
        let ceiling = game::xp_to_reach(level + 1);
        let fraction = if ceiling > floor {
            (xp - floor) as f64 / (ceiling - floor) as f64
        } else {
            1.0
        };
        lines.push(format!(
            " Lv {} {} {}/{} XP",
            level,
            output::bar(fraction, 20, PINK),
            xp,
            ceiling
        ));
        lines.push(String::new());
        lines.push(format!(
            " {} streak {}d (best {})",
            paint(glyph::HEART_FILLED, PINK),
            self.state.player.streak_days,
            self.state.player.best_streak
        ));
        lines.push(String::new());

        for domain in DOMAINS {
            let total = self
                .deck
                .cards
                .iter()
                .filter(|card| card.domain == domain)
                .count();
            if total == 0 {
                continue;
            }
            let completed =
                self.deck
                    .cards
                    .iter()
                    .filter(|card| {
                        card.domain == domain
                            && self.state.cards.get(&card.id).is_some_and(|cs| {
                                matches!(cs.status, Status::Done | Status::Mastered)
                            })
                    })
                    .count();
            let fraction = completed as f64 / total as f64;
            lines.push(format!(
                " {:<10} {}  {}/{}",
                paint(domain.key(), domain.color()),
                output::bar(fraction, 8, MINT),
                completed,
                total
            ));
        }

        lines.push(String::new());
        lines.push(format!(
            " {} soft progress is still progress",
            paint(glyph::FLOWER, PINK)
        ));

        while lines.len() + 2 < height {
            lines.push(String::new());
        }
        lines.push(String::new());
        lines.push(footer_keys(&[("esc", "back"), ("q", "quit")]));
        lines
    }

    fn header(&self, width: usize) -> String {
        let left = format!(
            " {} {} ",
            gradient("hippo", PINK, LAVENDER),
            paint(glyph::HEART, PINK)
        );
        let fill = width.saturating_sub(left.chars().count() + 1);
        format!("{left}{}", dim(&"─".repeat(fill)))
    }

    fn status_bar(&self) -> String {
        let xp = self.state.player.xp;
        let level = game::level_for_xp(xp);
        let floor = game::xp_to_reach(level);
        let ceiling = game::xp_to_reach(level + 1);
        let fraction = if ceiling > floor {
            (xp - floor) as f64 / (ceiling - floor) as f64
        } else {
            1.0
        };
        format!(
            " Lv {}  {}  {}/{} XP    {} {}d    {} cards",
            level,
            output::bar(fraction, 12, PINK),
            xp,
            ceiling,
            paint(glyph::HEART_FILLED, PINK),
            self.state.player.streak_days,
            self.deck.cards.len()
        )
    }
}

// ------------------------------------------------------------------- widgets

fn hero_box(card: &Card, inner: usize) -> Vec<String> {
    let rarity = card.rarity();
    let left = format!("─ {} {} ", glyph::HEART, rarity.label());
    let right = format!(
        " {} · {}h · difficulty {} ",
        card.domain.key(),
        card.hours,
        card.difficulty
    );
    let fill = inner.saturating_sub(left.chars().count() + right.chars().count());

    let mut lines = Vec::new();
    lines.push(format!(
        "╭{}{}{}╮",
        paint(&left, rarity.color()),
        "─".repeat(fill),
        dim(&right)
    ));
    lines.push(box_empty(inner));
    lines.push(box_text(inner, &bold(&card.title), &card.title));
    lines.push(box_empty(inner));
    if card.prereqs.is_empty() {
        let text = format!("{}h · go at your own pace", card.hours);
        lines.push(box_text(inner, &dim(&text), &text));
    } else {
        let text = format!("prereq  {}", card.prereqs.join(", "));
        lines.push(box_text(inner, &text, &text));
    }
    lines.push(format!("╰{}╯", "─".repeat(inner)));
    lines
}

fn box_empty(inner: usize) -> String {
    format!("│{}│", " ".repeat(inner))
}

fn box_text(inner: usize, styled: &str, visible: &str) -> String {
    let padding = inner.saturating_sub(1 + visible.chars().count());
    format!("│ {styled}{}│", " ".repeat(padding))
}

fn footer_keys(keys: &[(&str, &str)]) -> String {
    let mut parts = Vec::new();
    for (key, label) in keys {
        parts.push(format!(
            "{} {}",
            paint(&format!("[{key}]"), LAVENDER),
            dim(label)
        ));
    }
    format!(" {}", parts.join("   "))
}

// ---------------------------------------------------------------- text utils

fn wrap(text: &str, width: usize) -> Vec<String> {
    let width = width.max(10);
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        if !current.is_empty() && current.chars().count() + 1 + word.chars().count() > width {
            lines.push(current);
            current = String::new();
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

/// Truncate to `width` visible columns while keeping ANSI escape sequences.
fn clip(line: &str, width: usize) -> String {
    let mut out = String::new();
    let mut visible = 0;
    let mut chars = line.chars();
    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            out.push(ch);
            for next in chars.by_ref() {
                out.push(next);
                if next.is_ascii_alphabetic() {
                    break;
                }
            }
            continue;
        }
        if visible >= width {
            break;
        }
        out.push(ch);
        visible += 1;
    }
    out
}
