# hippo ♡

> A deck of hard concepts. One card,larp 4-8 hours, then level up.

A gamified learning system for people who live in a terminal. Every card is a
single concept with a structured learning path: objectives, curated resources,
one hands-on challenge, checkpoints, and a definition of "mastered".

The deck is made of plain TOML files.No extra stuff.
Just you, a random card, and a weekend.
<img width="880" height="635" alt="image" src="https://github.com/user-attachments/assets/bd0b4edb-ec5c-47d3-b621-68b4d34469c2" />

## Install

One line:

```bash
curl -fsSL https://raw.githubusercontent.com/0xClumzzy/hippo/main/install.sh | sh
```

From a checkout:

```bash
./install.sh                  # installs to ~/.local/bin
./install.sh --prefix /usr/local
./install.sh --uninstall
```

Or straight through cargo: `cargo install --path .`

## Domains

| key          | what's inside                                                        |
|--------------|----------------------------------------------------------------------|
| `cyber`      | cybersecurity, hacking, offensive/defensive basics, CTFs             |
| `research`   | how to read papers, find sources, think like a researcher             |
| `self`       | focus, habits, learning how to learn, note systems                    |
| `quant`      | forex, markets, backtesting, statistics for traders                   |
| `lowlevel`   | Rust, C, C++, Go: memory, pointers, toolchains, operating systems     |
| `langs`      | Python, Go, Lua, and language design in general                       |
| `ai`         | agents, harness engineering, transformers, evals, core ML concepts    |
| `philosophy` | epistemology, ethics of tech, mind, stoicism                          |
| `psychology` | cognition, bias, motivation, persuasion                              |
| `misc`       | fun tech-guru stuff: regex golf, terminal tricks, cryptography lore   |

## The loop

1. `hippo` deals you a random card from any domain; repeat `--domain` to narrow it.
2. You spend one or more sessions grinding it (reading, building, breaking).
3. `hippo done <id>` marks it complete: XP, level ups, streaks, achievements.
4. Completed cards resurface later as **review** draws on a **3d → 7d → 21d → 60d**
   schedule. Reviews give reduced XP and don't erase progress. Add notes with
   `hippo note <id> <text...>`; use `hippo note <id> --append <text...>` or
   `hippo note <id> --clear`.

## A card

```toml
id = "ai-agent-loop"
title = "Build an agent loop from scratch"
domain = "ai"
difficulty = 3          # 1-5
hours = 6               # 4-8
hook = "An agent is a while loop with tools. Build one in 200 lines."

prereqs = ["ai-llm-basics"]

objectives = [
  "Explain the observe -> think -> act loop",
  "Implement tool dispatch with a JSON schema",
  "Handle context overflow by truncation",
]

resources = [
  { kind = "read", title = "ReAct paper", url = "https://arxiv.org/abs/2210.03629" },
  { kind = "code", title = "opencode source", url = "https://github.com/sst/opencode" },
]

challenge = """
Write a minimal agent harness that can read files, run a shell command,
and stop with a final answer. No framework.
"""

checkpoints = [
  "Why is the agent loop a fixed point?",
  "What breaks first when the context window fills?",
]

mastery = [
  "Harness passes 5 scripted tasks",
  "You can explain tool-schema validation without notes",
]
```

## Commands

| command                | what it does                                     |
|------------------------|--------------------------------------------------|
| `hippo`                 | deal a random card                                |
| `hippo --domain ai`     | deal from one domain (repeatable)                  |
| `hippo start <id>`      | begin a session on a card                         |
| `hippo done <id>`       | complete it: XP, streak, achievements              |
| `hippo note <id> [text]` | view or set per-card notes                       |
| `hippo review`          | cards due for spaced review                       |
| `hippo list`            | browse the deck                                   |
| `hippo search [query]`  | search/filter by domain, status, difficulty        |
| `hippo stats`           | level, XP, streak, domain mastery                  |
| `hippo export --markdown` | export notes and progress as Markdown            |
| `hippo completions <shell>` | shell completions: `bash`, `zsh`, `fish`      |
| `hippo tui`    | full-screen terminal interface                    |
| `hippo check <file>`    | validate a card file                              |

## Search

```bash
hippo search rust ownership
hippo search agent --domain ai --status done --difficulty 3
```

## Markdown export

Output is written to stdout; redirect it to a file for your notes app:

```bash
hippo export --markdown > hippo.md
```

## Shell completions

```bash
# bash
hippo completions bash > ~/.local/share/bash-completion/completions/hippo
# zsh
hippo completions zsh > "${fpath[1]}/_hippo"
# fish
hippo completions fish > ~/.config/fish/completions/hippo.fish
```

## Boss cards

Boss cards are optional **8-hour capstones** that combine two domains. Set
`boss = true`, `hours = 8`, and `second_domain = "cyber"` (or another domain
different from `domain`) in a card. The bundled `ai-security-agent-boss` card
combines `ai` + `cyber`. Find capstones with `hippo search boss`.

## Status

alive: `hippo`, `start`, `done`, `note`, `review`, `list`, `search`, `stats`,
`export`, `completions`, `check`.
Build with `cargo build --release`, then run `./target/release/hippo`.
See [ROADMAP.md](ROADMAP.md) for what's next and [docs/DESIGN.md](docs/DESIGN.md)
for the internals.
