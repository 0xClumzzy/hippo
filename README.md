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

1. `hippo` deals you a random card from the deck.
2. You spend one or more sessions grinding it (reading, building, breaking).
3. `hippo done <id>` marks it complete: XP, level ups, streaks, achievements.
4. Completed cards resurface later as **review** draws, spaced out like Anki,
   but at the concept level instead of the flashcard level.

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
| `hippo review`          | cards due for spaced review                       |
| `hippo list`            | browse the deck                                   |
| `hippo stats`           | level, XP, streak, domain mastery                  |
| `hippo tui` _(v0.4)_    | full-screen terminal interface                    |
| `hippo check <file>`    | validate a card file                              |

## Status

alive: `hippo`, `start`, `done`, `review`, `list`, `stats`, `check`.
Build with `cargo build --release`, then run `./target/release/hippo`.
See [ROADMAP.md](ROADMAP.md) for what's next and [docs/DESIGN.md](docs/DESIGN.md)
for the internals.
