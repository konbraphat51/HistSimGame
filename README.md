# HistSimGame

> Japanese version: [README.ja.md](./README.ja.md)

A grand strategy game (working title **LONGUE DURÉE**) played on the real world map, in which the regime you lead — band egalitarianism ("primitive communism"), tributary empire, feudalism, liberal capitalism, central planning, ... — changes **how the game is played**: your actions, the information you see, the currency you spend to act and the yardstick of success. Polities with different economic systems trade through explicit **exchange protocols** (gift, tribute, port of trade, market, bilateral clearing).

The long-term design spans from the emergence of _Homo sapiens_ to interstellar competition with alien civilizations ([Docs/Design/Overview.md](./Docs/Design/Overview.md)). The current code is a **simple playable prototype**: 1840–1991, 8 polities, 5 regime lenses, 5 protocols, in a terminal UI ([Docs/Architecture.md](./Docs/Architecture.md)).

## Setup (first time)

Requirements: [Rust](https://rustup.rs/) (stable, 2024 edition) and a terminal with Unicode support (Windows Terminal works).

```bash
git clone https://github.com/konbraphat51/HistSimGame.git
cd HistSimGame
cargo run --release -p histsim_tui
```

## Run (second time and later)

```bash
cargo run --release -p histsim_tui                 # main prototype (1840 scenario)
cargo run --release -p histsim_lab                 # experience labs (one prototype per design aspect)
cargo run --release -p histsim_lab -- heritage 42  # open a lab directly with a fixed seed
```

## How to Play

Choose a polity on the start screen (Up/Down, Enter). The game starts paused.

| Key                   | Action                                        |
| --------------------- | --------------------------------------------- |
| Space                 | Pause / resume                                |
| `+` / `-`             | Speed 1–5                                     |
| `1`–`5`               | Tabs: Overview, Actions, Exchange, World, Log |
| `v`                   | Cycle map view (World / Europe / East Asia)   |
| `[` / `]`             | Select previous / next region                 |
| Up/Down, `j`/`k`      | Move selection                                |
| Enter                 | Perform action / propose exchange             |
| Tab / Shift-Tab       | Move between exchange form fields             |
| Left/Right, PgUp/PgDn | Change a form field / quantity                |
| `x`                   | Close the selected exchange channel           |
| `?`                   | Help                                          |
| `q`                   | Quit                                          |

Try the same scenario as Great Britain (exact market figures), Qing (census-limited figures, port of trade), Zomia Highlanders (words instead of numbers, fog of war), and force a revolution to experience Central Planning (biased plan reports with confidence bands).

## Important Commands

```bash
cargo test                                          # all tests (core + TUI + lab rendering tests)
cargo run --release -p histsim_lab -- [lab] [seed]  # experience labs (lab: heritage, divergence, knowledge, culture, allocation, legal, warfare, colony, firm, gateway, encounter, regimes)
cargo run -p histsim_core --example headless_run    # AI-only 150-year run with decade summaries
cargo fmt && cargo clippy                           # format and lint Rust
pnpm dlx prettier@3 --write "**/*.md"               # format Markdown
```

## Documents

- Design: [Docs/Design/](./Docs/Design/). Start with [Overview.md](./Docs/Design/Overview.md); its §12 lists all 28 design documents (regimes, exchange, economy, map, geography, language and heritage, culture, technology, law, war, AI, eras, space, UI, events, progression, presentation, multiplayer, evaluation, references)
- Experience labs: [Docs/Labs/README.md](./Docs/Labs/README.md). Five-minute playable prototypes of twelve design aspects (language and heritage, geography and divergence, technology, culture and religion, economy, law and agency, war and bargaining, space colony, firms under host regimes, firms as gateways, encounters between systems, four new regimes) with play guides
- Code architecture: [Docs/Architecture.md](./Docs/Architecture.md)
