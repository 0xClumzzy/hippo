# hippo design notes

Internals: data model, draw algorithm, progression math, and the module sketch.
This is a plan, not a promise - details will move once code exists.

## Module layout

```
src/
  main.rs      entry point, arg dispatch
  cli.rs       command parsing and help text
  card.rs      Card schema, parsing, validation
  deck.rs      deck discovery and merging (built-in + user deck)
  state.rs     player state, persistence, XDG paths
  draw.rs      weighted selection and review scheduling
  game.rs      XP, levels, streaks, achievements
  ui.rs        palette, paint/dim/gradient, heartbeat spinner
  output.rs    card rendering (CLI)
  tui.rs       crossterm event loop + hand-drawn screens
deck/
  ai/agent-loop.toml
  cyber/heap-exploitation-101.toml
  ...
```

Small and boring on purpose: one job per module, no frameworks.

## Card schema

`Card` is deserialized from TOML with `serde`:

```rust
struct Card {
    id: String,              // "<domain>-<slug>", unique across the deck
    title: String,
    domain: Domain,          // enum, one of the ten domain keys
    difficulty: u8,          // 1..=5
    hours: u8,               // 4..=8
    hook: String,
    prereqs: Vec<String>,    // card ids
    objectives: Vec<String>,
    resources: Vec<Resource>,
    challenge: String,
    checkpoints: Vec<String>,
    mastery: Vec<String>,
    boss: bool,                // optional 8h capstone across two domains
    second_domain: Option<Domain>,
}

struct Resource {
    kind: ResourceKind,      // read | watch | code | paper | tool
    title: String,
    url: Option<String>,
}
```

Validation rules (`hippo check`): id matches the parent domain, difficulty and
hours in range, at least 1 objective / resource / checkpoint / mastery item,
prereqs point at known cards (warning, not error - decks can be partial).

Rarity is *derived*, not stored: a function of difficulty and hours.

```
common     difficulty 1-2, hours 4-5
rare       difficulty 3,   hours 5-6
epic       difficulty 4,   hours 6-7
legendary  difficulty 5,   hours 8
```

Ties go to the higher tier. A 5-difficulty, 4-hour card is still legendary;
rarity is about the grind, not the clock.

## Deck resolution

Two directories, merged by id (user wins on conflict):

1. Built-in deck: `deck/` shipped with the binary, embedded with
   `include_str!` or found relative to the repo during development.
2. User deck: `$XDG_CONFIG_HOME/hippo/deck/` - same layout, `domain/slug.toml`.

`hippo check` runs on both at load and reports problems without dying: one bad
card should never eat the whole deck.

## Player state

`$XDG_DATA_HOME/hippo/state.toml` (default `~/.local/share/hippo/state.toml`):

```toml
[player]
xp = 340
level = 3
streak_days = 5
best_streak = 9
last_active = "2026-12-11"
achievements = ["first-card", "polyglot"]

[cards.ai-agent-loop]
status = "done"          # unseen | drawn | active | done | mastered
draws = 2
last_drawn = "2026-12-09"
completed = "2026-12-11"
next_review = "2026-12-14"
review_interval_days = 3
notes = "tool schema validation was the hard part"
```

Status flow: `unseen -> drawn -> active -> done -> (review) -> mastered`.
`mastered` after three good reviews. Writes are atomic (write temp, rename) so
a crash mid-session can't corrupt progress.

## Draw algorithm

1. **Filter.** Drop cards already `active` (one at a time) and cards whose
   prereqs are not done - unless `--no-prereqs`.
2. **Score.** Each candidate gets a weight:

   ```
   weight = domain_weight      // user interest, default 1.0, configurable
          * rarity_base        // common 1.0, rare 0.8, epic 0.5, legendary 0.3
          * recency_penalty    // 0 if drawn in the last 3 draws, else 1
          * difficulty_fit     // peaks at player level, falls off gently
   ```

3. **Pick.** Weighted random. If the deck is empty after filtering, say why
   (e.g. "everything left has unmet prerequisites") instead of picking nothing.

Review draws come from a separate queue: `done` cards whose `next_review` is
due, oldest first. They print a condensed card (checkpoints only) and restore
some mastery XP.

## Progression math

```
xp_gain  = hours * 10 * difficulty * rarity_mult * streak_bonus
rarity_mult  = 1.0 / 1.25 / 1.5 / 2.0        (common..legendary)
streak_bonus = 1.0 + min(streak_days, 5) * 0.1
level_xp(l)  = 100 * l^1.5                    // cumulative threshold
```

So a 6h, difficulty-3 rare card on a 5-day streak gives
`6*10*3*1.25*1.5 = 337 XP` - roughly a level early on, a fraction later.

Review scheduling: first completion sets `next_review` three days out; good
reviews advance `review_interval_days` 3 → 7 → 21 → 60 (then repeat 60).
Review XP is 35% of a fresh-card payout; progress, mastery, notes, and the
original `completed` date are not reset.

Streaks: one activity per day counts. Missing a day resets to 0, and the
`last_active` date decides whether today extends the streak or starts fresh.

## UI language (hug-inspired)

Same softness as `hug`: pastel truecolor, hand-rolled ANSI (no color crate),
`NO_COLOR` / `TERM=dumb` aware, rounded frames `╭ ╮ ╰ ╯`, lowercase microcopy,
a gradient wordmark (pink -> lavender), and a heartbeat spinner `♡ ♥ ♥ ♡` while
the deck loads. Leaving says `♡ take your time`.

House style is dingbats, not emoji: `♡ ♥ ❀ ☙ ✎ ☾ ★ ☆ ✧` (see MOCKUPS.md
for names and code points). They are monochrome, take the terminal color, and
behave in narrow terminals. Single-width ones may live inside aligned frames;
anything of uncertain width stays in free-form lines - measure with
`unicode-width` if that ever becomes a question.

Copy has feelings, but never pressure: level ups celebrate, missed streaks get
a nap not a scolding (`☾ your streak took a nap`), empty states are gentle
(`☾ the deck is resting`).

Palette:

```
pink      #FF8FAB   hearts, titles, legendary, wordmark start
lavender  #C4B5FD   epic, frames, quotes, numbers, wordmark end
mint      #A8E6CF   rare, checkmarks, inline code
red       #FF6363   errors only, never gameplay
dim                 secondary text, unseen cards, rules
```

Rarity: common = dim, rare = mint, epic = lavender, legendary = pink.
Domain accents are pastel variants of the same family (see MOCKUPS.md).

## TUI sketch (v0.4)

```
 draw ♡ ────────────────────────────────────────────────────────
 Lv 3  ▓▓▓▓▓▓▓░░░░░  340/520 XP    streak 5d    42 cards

    ╭───────────────────────────────────────────╮
    │  ♡ epic                                   │
    │                                           │
    │  Build an agent loop from scratch         │
    │                                           │
    │  ai · 6h · difficulty 3                   │
    │  prereq  ai-llm-basics ✓                  │
    ╰───────────────────────────────────────────╯

    "an agent is a while loop with tools.
     build one in 200 lines."

 [d] draw   [↵] start   [l] deck   [s] stats   [q] quit
────────────────────────────────────────────────────────────────
```

Keys: `j/k` scroll, `d` draw, `enter` start/done, `l` deck browser,
`s` stats, `q` quit. In Deck, `j/k` move within a page; `h/l` or arrow keys
change pages. Thin page frames and rounded inner-card frames are intentional.

## Dependency policy

Keep it lean, in the spirit of the rest of this workspace:

- `serde` + `toml` - card and state parsing, non-negotiable convenience
- `rand` - weighted draw; could be hand-rolled (`xorshift`) if we want zero-dep
- `crossterm` - key input, raw mode, and alternate screen for the TUI
- `ratatui` - not needed: the TUI renders by hand through `ui.rs`

Color is hand-rolled truecolor ANSI like hug (`ui.rs`), so no color crate.
No async runtime. No database. Files are the database.
