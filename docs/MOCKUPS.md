# hippo mockups ♡

What the tool looks like, before any code exists. Text mockups only - no pixel
promises. All layouts assume an 80-column terminal or wider.

The vibe is borrowed from `hug`: soft pastel truecolor, rounded frames,
lowercase microcopy, hearts where they make you smile - and a little more
feeling.

The decorative glyphs are Unicode text symbols (dingbats), not emoji: they are
single-width-ish, monochrome, and take the terminal color. Hearts inside frames,
flowers for feelings.

## `hippo` - deal a card

```
$ hippo

  ♡ something warm first. here's your card.

 ╭─ ♡ epic ────────────────────────────── ai · 6h · difficulty 3 ─╮
 │                                                                │
 │ Build an agent loop from scratch                               │
 │ An agent is a while loop with tools. Build one in 200 lines.   │
 │                                                                │
 │ prereq  ai-llm-basics ✓                                        │
 ╰────────────────────────────────────────────────────────────────╯

 ❀ objectives
   · explain the observe → think → act loop
   · implement tool dispatch with a JSON schema
   · handle context overflow by truncation

 ☙ resources
   read   ReAct paper        arxiv.org/abs/2210.03629
   code   opencode source    github.com/sst/opencode

 ✎ challenge
   write a minimal agent harness that can read files, run a shell
   command, and stop with a final answer. no framework.

 ☾ checkpoints
   ? why is the agent loop a fixed point?
   ? what breaks first when the context window fills?

 ★ mastery
   ✓ harness passes 5 scripted tasks
   ✓ you can explain tool-schema validation without notes

 ♡ go at your own pace
 draw start ai-agent-loop    begin a session
 draw done  ai-agent-loop    mark complete

 [d] another card · [q] leave
```

## `hippo done` - the payoff

```
$ hippo done ai-agent-loop

  ✓ done · Build an agent loop from scratch
  +337 XP   (6h · difficulty 3 · epic · 5d streak)

  ██████████████████░░░░  520 / 520 XP
  ❀ level up! Lv 3 → Lv 4 ✧
  ★ achievement · loop whisperer

  you're becoming dangerous. in a nice way. ♡
```

## `hippo stats`

```
$ hippo stats

  clumzzy · Lv 3 ❀
  ██████████░░░░░░░░░░░░  340 / 520 XP

  ♥ streak 5d (best 9)      12 done · 3 mastered · 42 in deck

  domains
    ai          ████████░░   8/10
    cyber       █████░░░░░   5/10
    lowlevel    ███░░░░░░░   3/10
    quant       ██░░░░░░░░   2/10
    philosophy  █░░░░░░░░░   1/10

  your heart belongs to ai (8/10) ♡

  rarity
    common 14 · rare 9 · epic 4 · legendary 1

  achievements
    ★ first-card   ★ polyglot   ★ night-owl   ☆ 5-streak   ☆ legend

  ❀ soft progress is still progress
```

## `hippo list --domain ai`

```
$ hippo list --domain ai

  ai · 10 cards

  [done]    ai-llm-basics      transformer internals, from scratch     6h  rare
  [active]  ai-agent-loop      build an agent loop from scratch        6h  epic
  [ ]       ai-evals           write your first eval harness          5h  rare
  [ ]       ai-tokenizers      tokenizers are just lookups            4h  common
  [ ]       ai-rl-basics       RLHF without the math                  7h  epic
```

## `hippo review` - spaced resurfacing

```
$ hippo review

  ❀ 2 cards due - a little refresh

  [3d]   cyber-heap-101      heap exploitation basics      15m review
  [7d]   quant-orderbook     build a toy order book        20m review

  draw start cyber-heap-101   begin review
```

Nothing due:

```
$ hippo review

  ☾ nothing due - the deck is resting

  draw another? [d] · [q] leave
```

## TUI - home

```
 draw ♡ ────────────────────────────────────────────────────────
 Lv 3  ▓▓▓▓▓▓▓░░░░░  340/520 XP   ♥ 5d   42 cards

    ✧ ╭───────────────────────────────────────────╮
       │  ♡ epic                                   │
       │                                           │
       │  Build an agent loop from scratch         │
       │                                           │
       │  ai · 6h · difficulty 3                   │
       │  prereq  ai-llm-basics ✓                  │
       ╰───────────────────────────────────────────╯

    "an agent is a while loop with tools.
     build one in 200 lines."

 ♡ settle in · [d] draw  [↵] start  [l] deck  [s] stats  [q] quit
────────────────────────────────────────────────────────────────
```

## TUI - deck browser

```
 draw ♡ ────────────────────────────────────────────────────────
 deck · 42 cards                     filter: ai

  ▸ [done]    ai-llm-basics    transformer internals           6h  rare
    [active]  ai-agent-loop    build an agent loop from scratch 6h epic
    [ ]       ai-evals         write your first eval harness   5h  rare
    [ ]       ai-tokenizers    tokenizers are just lookups     4h  common
    [ ]       ai-rl-basics     RLHF without the math           7h  epic

  ❀ 12 done · 3 mastered · you're growing

 [j/k] move  [enter] open  [/] filter  [esc] back
────────────────────────────────────────────────────────────────
```

## TUI - stats

```
 draw ♡ ────────────────────────────────────────────────────────
 stats

  Lv 3 · 340/520 XP · ♥ streak 5d (best 9)

  ai          ████████░░  8/10
  cyber       █████░░░░░  5/10
  lowlevel    ███░░░░░░░  3/10
  quant       ██░░░░░░░░  2/10
  philosophy  █░░░░░░░░░  1/10

  ★ first-card  ★ polyglot  ★ night-owl  ☆ 5-streak  ☆ legend

  ❀ soft progress is still progress

 [esc] back
────────────────────────────────────────────────────────────────
```

## Gentle failure states

A missed day should feel like a nap, not a punishment.

```
  ☾ your streak took a nap (was 9d) - today starts a new one
```

```
  ♡ nothing here yet - draw your first card when you're ready
```

```
  ☾ card not found · maybe it's resting in the user deck?
```

## Glyph palette

Unicode text symbols, not emoji. Names are the official Unicode names.

| glyph | name                             | code point | used for              |
|-------|----------------------------------|------------|------------------------|
| ♡     | WHITE HEART SUIT                 | U+2661     | house style, frames   |
| ♥     | BLACK HEART SUIT                 | U+2665     | streaks, spinner      |
| ❀     | WHITE FLORETTE                   | U+2740     | growth, objectives    |
| ☙     | REVERSED ROTATED FLORAL HEART BULLET | U+2619  | resources            |
| ✎     | LOWER RIGHT PENCIL               | U+270E     | challenges            |
| ☾     | LAST QUARTER MOON                | U+263E     | thinking, rest        |
| ★     | BLACK STAR                       | U+2605     | mastery, achievements |
| ☆     | WHITE STAR                       | U+2606     | locked achievements   |
| ✧     | WHITE FOUR POINTED STAR          | U+2727     | celebration           |

## Palette & little rituals

Truecolor ANSI, hand-rolled like hug (no color crate), `NO_COLOR` and
`TERM=dumb` aware.

| color    | hex       | used for                                  |
|----------|-----------|-------------------------------------------|
| pink     | `#FF8FAB` | hearts, titles, legendary, wordmark start  |
| lavender | `#C4B5FD` | epic, frames, quotes, numbers, wordmark end|
| mint     | `#A8E6CF` | rare, checkmarks, inline code              |
| red      | `#FF6363` | errors only, never gameplay               |
| dim      | -         | secondary text, unseen cards, rules       |

Rarity: common = dim, rare = mint, epic = lavender, legendary = pink.

Domain accents (pastel): ai = lavender, cyber = pink, lowlevel = periwinkle
`#A5D8FF`, quant = mint, langs = peach `#FFD8A8`, philosophy = butter
`#FFE8A3`, psychology = lilac `#E5C7FF`, research = cream, self = rose,
misc = seafoam.

Little rituals:

- every frame is rounded: `╭ ╮ ╰ ╯`
- section labels are lowercase, with one glyph each: `❀ objectives`,
  `☙ resources`, `✎ challenge`, `☾ checkpoints`, `★ mastery`
- the wordmark fades pink -> lavender
- a heartbeat spinner `♡ ♥ ♥ ♡` while the deck loads
- leaving says `♡ take your time`
- level ups celebrate, streaks never scold
