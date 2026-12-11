# hippo roadmap

What works, what's next, and how the hard parts could be solved.
No promises, no dates - just a wishlist, easiest wins first.

Legend: `[x]` done · `[~]` partly possible today · `[ ]` planned

## v0.1 - deal me a card

The smallest thing that is already useful.

- [x] Cargo project, `hippo` binary
- [x] Card schema (`serde`) + deck loader that walks `deck/**/*.toml`
- [x] Weighted random draw with a "no repeat twice in a row" rule
- [x] Pretty terminal output for a card (ANSI colors, no TUI yet)
- [x] Player state persisted to `$XDG_DATA_HOME/hippo/state.toml`
- [x] A starter deck of 8 cards across the domains

**Win condition:** you can run `hippo` and get a card you actually want to grind.

## v0.2 - the grind

Make it a game, not a random file picker.

- [x] `hippo start <id>` / `hippo done <id>` session flow
- [x] XP, levels, streaks
- [x] Rarity tiers derived from difficulty + hours (common -> legendary)
- [x] Basic achievements ("first card", "polyglot", "5-day streak", "legend")
- [x] `hippo stats` with domain mastery bars

**Win condition:** finishing a card feels good enough to open the tool again.

## v0.3 - the deck

Content and curation.

- [x] `hippo list`, filters by domain
- [x] `hippo check <file>` card validation with friendly errors
- [x] User deck directory merged with the built-in one
- [x] 88 cards across all domains
- [ ] Boss cards: 8h capstones that combine two domains

**Win condition:** the deck is big enough that draws feel surprising.

## v0.4 - the TUI

- [ ] `hippo tui` with ratatui (or crossterm if we stay minimal)
- [ ] Screens: home (draw), card view (scroll), deck browser, stats
- [ ] Vim-ish keys: `j/k`, `d` draw, `enter` start, `q` quit
- [ ] One accent color per domain

**Win condition:** you use the TUI by choice, not the CLI.

## v0.5 - memory

- [ ] Spaced review queue for completed cards (3d -> 7d -> 21d -> 60d)
- [ ] Review draws give reduced XP, but keep mastery from decaying
- [ ] Notes per card, stored next to your state
- [ ] Export: `hippo export --markdown` for your notes app

## v1.0 - the grimoire

- [ ] 100+ curated cards
- [x] `install.sh` like the other projects here (curl-pipeable)
- [ ] Themeable output, config file
- [ ] Shell completions

## Open questions

- **Name.** `hippo` is a placeholder. Alternatives: `grind`, `tome`, `deck`, `quest`.
- **Dependencies.** tumi is zero-dep. This one probably needs `serde`, `toml`,
  `rand`, `crossterm`; `ratatui` only for the TUI. Is that acceptable?
- **Card granularity.** One concept per card, or split a concept into
  "theory card" + "build card"?
- **Review economics.** Should reviews cost time and give XP, or be free?
- **Hours honesty.** 4-8h is the promise. Do we gate `done` behind a minimum
  session time, or trust the player?
