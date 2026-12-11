//! Command line parsing - hand-rolled, no clap.

use std::path::PathBuf;

use crate::card::Domain;
use crate::ui;

pub enum Command {
    Draw { domains: Vec<Domain> },
    Start { id: String },
    Done { id: String },
    List { domain: Option<Domain> },
    Domains,
    Stats,
    Review,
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
        "review" => Ok(Command::Review),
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
        ("hippo", "deal a random card"),
        ("hippo --domain ai", "deal from one domain (repeatable)"),
        ("hippo start <id>", "begin a session"),
        ("hippo done <id>", "finish it: xp, streak, achievements"),
        ("hippo review", "cards due for review"),
        ("hippo list [--domain]", "browse the deck"),
        ("hippo domains", "list the domains"),
        ("hippo stats", "level, xp, streak, mastery"),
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
