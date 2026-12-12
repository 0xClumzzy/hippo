//! Command line parsing - hand-rolled, no clap.

use std::path::PathBuf;

use crate::card::Domain;
use crate::ui;

pub enum NoteAction {
    Show,
    Set(String),
    Append(String),
    Clear,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchStatus {
    Unseen,
    Drawn,
    Active,
    Done,
    Mastered,
}

impl SearchStatus {
    pub fn key(self) -> &'static str {
        match self {
            SearchStatus::Unseen => "unseen",
            SearchStatus::Drawn => "drawn",
            SearchStatus::Active => "active",
            SearchStatus::Done => "done",
            SearchStatus::Mastered => "mastered",
        }
    }

    fn parse(value: Option<&String>) -> Result<Self, String> {
        let value = value.ok_or("--status needs a value")?;
        match value.as_str() {
            "unseen" => Ok(SearchStatus::Unseen),
            "drawn" => Ok(SearchStatus::Drawn),
            "active" => Ok(SearchStatus::Active),
            "done" => Ok(SearchStatus::Done),
            "mastered" => Ok(SearchStatus::Mastered),
            other => Err(format!(
                "unknown status: {other} (try unseen, drawn, active, done, mastered)"
            )),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CompletionShell {
    Bash,
    Zsh,
    Fish,
}

impl CompletionShell {
    fn parse(value: Option<&String>) -> Result<Self, String> {
        let value = value.ok_or("completions needs a shell: bash, zsh, or fish")?;
        match value.as_str() {
            "bash" => Ok(CompletionShell::Bash),
            "zsh" => Ok(CompletionShell::Zsh),
            "fish" => Ok(CompletionShell::Fish),
            other => Err(format!("unknown shell: {other} (try bash, zsh, fish)")),
        }
    }
}

pub enum Command {
    Draw { domains: Vec<Domain> },
    Start { id: String },
    Done { id: String },
    Note { id: String, action: NoteAction },
    List { domain: Option<Domain> },
    Domains,
    Stats,
    Review,
    ExportMarkdown,
    Search {
        query: String,
        domain: Option<Domain>,
        status: Option<SearchStatus>,
        difficulty: Option<u8>,
    },
    Completions {
        shell: CompletionShell,
    },
    CompleteCardIds,
    Tui,
    Check { path: PathBuf },
    Help,
}

pub fn parse(args: &[String]) -> Result<Command, String> {
    let Some(first) = args.first().map(String::as_str) else {
        return Ok(Command::Draw { domains: Vec::new() });
    };

    match first {
        "draw" => parse_draw_filter(&args[1..]),
        "start" | "done" => {
            let id = args
                .get(1)
                .ok_or_else(|| format!("{first} needs a card id"))?
                .clone();
            if args.len() > 2 {
                return Err(format!("unexpected argument: {}", args[2]));
            }
            if first == "start" {
                Ok(Command::Start { id })
            } else {
                Ok(Command::Done { id })
            }
        }
        "note" => parse_note(&args[1..]),
        "list" => {
            let mut domain_filter = None;
            let mut rest = args[1..].iter();
            while let Some(arg) = rest.next() {
                match arg.as_str() {
                    "--domain" | "-d" => domain_filter = Some(domain(rest.next())?),
                    other => return Err(format!("unexpected argument: {other}")),
                }
            }
            Ok(Command::List {
                domain: domain_filter,
            })
        }
        "stats" => Ok(Command::Stats),
        "domains" => Ok(Command::Domains),
        "tui" => Ok(Command::Tui),
        "review" => Ok(Command::Review),
        "export" => {
            if args.get(1).map(String::as_str) != Some("--markdown") {
                return Err("export needs `--markdown`".to_string());
            }
            if args.len() > 2 {
                return Err(format!("unexpected argument: {}", args[2]));
            }
            Ok(Command::ExportMarkdown)
        }
        "search" => parse_search(&args[1..]),
        "completions" => {
            if args.len() > 2 {
                return Err(format!("unexpected argument: {}", args[2]));
            }
            Ok(Command::Completions {
                shell: CompletionShell::parse(args.get(1))?,
            })
        }
        "__complete-card-ids" => Ok(Command::CompleteCardIds),
        "check" => {
            let path = args.get(1).ok_or("check needs a card file")?;
            Ok(Command::Check {
                path: PathBuf::from(path),
            })
        }
        "help" | "--help" | "-h" => Ok(Command::Help),
        other if other.starts_with('-') => parse_draw_filter(args),
        other => Err(format!("unknown command: {other}")),
    }
}

fn parse_note(args: &[String]) -> Result<Command, String> {
    let id = args.first().ok_or("note needs a card id")?.clone();
    let rest = &args[1..];
    let action = if rest.is_empty() {
        NoteAction::Show
    } else {
        match rest[0].as_str() {
            "--clear" if rest.len() == 1 => NoteAction::Clear,
            "--clear" => return Err("unexpected argument after --clear".to_string()),
            "--append" => {
                let text = rest[1..].join(" ");
                if text.trim().is_empty() {
                    return Err("--append needs note text".to_string());
                }
                NoteAction::Append(text)
            }
            _ => {
                let text = rest.join(" ");
                if text.trim().is_empty() {
                    NoteAction::Clear
                } else {
                    NoteAction::Set(text)
                }
            }
        }
    };
    Ok(Command::Note { id, action })
}

fn parse_search(args: &[String]) -> Result<Command, String> {
    let mut query = Vec::new();
    let mut domain_filter = None;
    let mut status = None;
    let mut difficulty = None;
    let mut rest = args.iter();

    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--domain" | "-d" => domain_filter = Some(domain(rest.next())?),
            "--status" => status = Some(SearchStatus::parse(rest.next())?),
            "--difficulty" => {
                let value = rest.next().ok_or("--difficulty needs a value")?;
                let parsed = value
                    .parse::<u8>()
                    .map_err(|_| format!("invalid difficulty: {value} (try 1-5)"))?;
                if !(1..=5).contains(&parsed) {
                    return Err(format!("invalid difficulty: {value} (try 1-5)"));
                }
                difficulty = Some(parsed);
            }
            other if other.starts_with("--") => return Err(format!("unexpected argument: {other}")),
            other => query.push(other),
        }
    }

    Ok(Command::Search {
        query: query.join(" "),
        domain: domain_filter,
        status,
        difficulty,
    })
}

fn parse_draw_filter(args: &[String]) -> Result<Command, String> {
    let mut domains = Vec::new();
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--domain" | "-d" => domains.push(domain(rest.next())?),
            other => return Err(format!("unexpected argument: {other}")),
        }
    }
    Ok(Command::Draw { domains })
}

fn domain(value: Option<&String>) -> Result<Domain, String> {
    let value = value.ok_or("--domain needs a value")?;
    Domain::from_key(value)
        .ok_or_else(|| format!("unknown domain: {value} (try cyber, ai, lowlevel...)"))
}

pub fn print_help() {
    println!();
    println!(
        "  {} {}",
        ui::paint(ui::glyph::HEART, ui::PINK),
        ui::gradient("hippo", ui::PINK, ui::LAVENDER)
    );
    println!("  {}", ui::dim("a cozy deck of hard concepts"));
    println!();
    println!("  {}", ui::dim("usage"));
    for (cmd, desc) in [
        ("hippo", "deal random card from any domain"),
        (
            "hippo --domain ai",
            "restrict draws to one domain (repeatable)",
        ),
        ("hippo start <id>", "begin a session"),
        ("hippo done <id>", "finish it: xp, streak, achievements"),
        (
            "hippo note <id> [text...]",
            "view/set notes (--append, --clear)",
        ),
        ("hippo review", "cards due for review"),
        ("hippo list [--domain]", "browse the deck"),
        ("hippo search [query...]", "search/filter the deck"),
        ("hippo domains", "list the domains"),
        ("hippo stats", "level, xp, streak, mastery"),
        ("hippo export --markdown", "export notes and progress"),
        ("hippo completions <shell>", "bash, zsh, fish completions"),
        ("hippo tui", "full-screen terminal interface"),
        ("hippo check <file>", "validate a card file"),
    ] {
        println!(
            "    {} {}",
            ui::paint(&format!("{cmd:<22}"), ui::LAVENDER),
            ui::dim(desc)
        );
    }
    println!();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn no_args_draws_from_any_domain() {
        let command = parse(&[]).unwrap();
        match command {
            Command::Draw { domains } => assert!(domains.is_empty()),
            _ => panic!("expected a draw"),
        }
    }

    #[test]
    fn draw_without_domain_filter_keeps_every_domain() {
        let command = parse(&args(&["draw"])).unwrap();
        match command {
            Command::Draw { domains } => assert!(domains.is_empty()),
            _ => panic!("expected a draw"),
        }
    }

    #[test]
    fn search_accepts_query_and_filters() {
        match parse(&args(&[
            "search",
            "rust",
            "ownership",
            "--domain",
            "lowlevel",
            "--status",
            "done",
            "--difficulty",
            "3",
        ]))
        .unwrap()
        {
            Command::Search {
                query,
                domain,
                status,
                difficulty,
            } => {
                assert_eq!(query, "rust ownership");
                assert_eq!(domain, Some(Domain::Lowlevel));
                assert_eq!(status, Some(SearchStatus::Done));
                assert_eq!(difficulty, Some(3));
            }
            _ => panic!("expected a search"),
        }
    }

    #[test]
    fn markdown_export_completions_and_boss_commands_parse() {
        match parse(&args(&["export", "--markdown"])).unwrap() {
            Command::ExportMarkdown => {}
            _ => panic!("expected markdown export"),
        }

        match parse(&args(&["completions", "zsh"])).unwrap() {
            Command::Completions {
                shell: CompletionShell::Zsh,
            } => {}
            _ => panic!("expected zsh completions"),
        }
    }

    #[test]
    fn note_accepts_view_set_append_and_clear() {
        match parse(&args(&["note", "ai-agent-loop"])).unwrap() {
            Command::Note {
                id,
                action: NoteAction::Show,
            } => assert_eq!(id, "ai-agent-loop"),
            _ => panic!("expected a note view"),
        }

        match parse(&args(&["note", "ai-agent-loop", "remember", "this"])).unwrap() {
            Command::Note {
                action: NoteAction::Set(text),
                ..
            } => assert_eq!(text, "remember this"),
            _ => panic!("expected a note edit"),
        }

        match parse(&args(&[
            "note",
            "ai-agent-loop",
            "--append",
            "more",
            "notes",
        ]))
        .unwrap()
        {
            Command::Note {
                action: NoteAction::Append(text),
                ..
            } => assert_eq!(text, "more notes"),
            _ => panic!("expected a note append"),
        }

        match parse(&args(&["note", "ai-agent-loop", "--clear"])).unwrap() {
            Command::Note {
                action: NoteAction::Clear,
                ..
            } => {}
            _ => panic!("expected a note clear"),
        }
    }
}
