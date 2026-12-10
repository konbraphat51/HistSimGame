# Prototype Architecture

> Japanese version: [Architecture.ja.md](./Architecture.ja.md). Design: [Design/Overview.md](./Design/Overview.md)

The prototype is a Cargo workspace with three crates:

| Crate          | Directory            | Responsibility                                                                                     |
| -------------- | -------------------- | -------------------------------------------------------------------------------------------------- |
| `histsim_core` | `Crates/HistSimCore` | UI-agnostic simulation: regimes, governance lenses, economy, exchange protocols, AI, 1840 scenario |
| `histsim_tui`  | `Crates/HistSimTui`  | Terminal frontend (ratatui + crossterm) on the real world map; binary `histsim`                    |
| `histsim_lab`  | `Crates/HistSimLab`  | Experience labs: one small playable prototype per design aspect; binary `histsim-lab`              |

The core never depends on the frontend, so a graphical frontend (e.g. egui or Bevy) can be added later without touching the simulation.

## Prototype Scope

The prototype implements a reduced version of vertical slice S1 ([Design/Overview.md](./Design/Overview.md) §9):

- 1840–1991, monthly ticks, 8 polities and 22 regions on the real map.
- 5 lenses: Band, Tributary, Feudal, Liberal Capitalism, Central Planning.
- 5 protocols: Gift, Tribute, Port of Trade, Market (specie), Bilateral Clearing.
- 3 goods: Grain, Manufactures, Luxury, plus specie (hard currency).
- Not yet: war, culture, the other eras, Japanese localization.

## Core Modules

| Module        | Responsibility                                                                                                                                                                    |
| ------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `regime.rs`   | `RegimeVector` (allocation mix, despotic power, society power), `Archetype` prototypes, hysteretic classifier                                                                     |
| `lens.rs`     | `Lens` per archetype: agency currency name, `InfoMode`, success metric; `present()` turns true values into what the player may see                                                |
| `world.rs`    | `World`, `Polity`, `Region`, monthly `tick()`: labor allocation, production, Malthusian land pressure, demography, de jure → de facto drift, stability, revolutions, crisis decks |
| `exchange.rs` | `Protocol`, `TradePolicy` (gateway), regime-specific valuation, negotiation, per-tick flows, leakage and contamination                                                            |
| `verb.rs`     | Lens-specific verbs and law verbs, their costs and effects                                                                                                                        |
| `ai.rs`       | Heuristic AI: stabilize, reform, trade                                                                                                                                            |
| `scenario.rs` | The 1840 scenario data                                                                                                                                                            |
| `rng.rs`      | Deterministic SplitMix64 and stable display noise                                                                                                                                 |

## Class Diagram

```mermaid
classDiagram
  class World {
    year, month
    regions: Vec~Region~
    polities: Vec~Polity~
    channels: Vec~Channel~
    tick()
    shared_protocols(a, b)
  }
  class Polity {
    regime: RegimeState
    laws: Laws
    stocks, specie, prices
    stability, tech, info_capacity, agency
    lens() Lens
    de_jure() RegimeVector
    tension() f64
  }
  class RegimeState {
    vector: RegimeVector
    active: Archetype
    classify() Option~Archetype~
  }
  class RegimeVector {
    alloc[reciprocity, redistribution, market]
    despotic, society
  }
  class Lens {
    agency_name
    info_mode: InfoMode
    present(value) Shown
  }
  class Channel {
    terms: ChannelProposal
    months_left, balance
  }
  class Protocol {
    <<enum>>
    can_speak(polity)
    params()
  }
  class Verb {
    <<enum>>
    lens_verbs(archetype)
    cost(archetype)
  }
  World "1" *-- "many" Polity
  World "1" *-- "many" Region
  World "1" *-- "many" Channel
  Polity *-- RegimeState
  RegimeState *-- RegimeVector
  Polity ..> Lens : active archetype selects
  Channel ..> Protocol
  Verb ..> Polity : perform()
```

## Monthly Tick

```mermaid
sequenceDiagram
  participant W as World::tick
  participant E as exchange::run_channels
  participant A as ai::run
  W->>W: update_labor (blend reciprocity / plan / market targets by allocation mix)
  W->>W: produce_and_consume (efficiency per mode, land pressure, prices)
  W->>E: flows, settlement (specie / clearing balance / prestige)
  E->>E: tech leakage, regime contamination, lapse incompatible channels
  W->>W: demography and research
  W->>W: politics (de jure pull, stability incl. fitness penalty, classify lens, revolution)
  W->>W: crisis deck of the active lens
  W->>A: AI polities act every 4 months
```

## Commands

```bash
cargo run --release -p histsim_tui                    # play
cargo run --release -p histsim_lab -- [lab] [seed]    # experience labs
cargo test                                             # all tests
cargo run -p histsim_core --example headless_run       # 150-year AI-only run with decade summaries
```

## TUI Modules

| File                                                               | Responsibility                                                   |
| ------------------------------------------------------------------ | ---------------------------------------------------------------- |
| `main.rs`                                                          | Terminal setup/teardown and the input/render loop                |
| `app.rs`                                                           | App state, input handling and real-time pacing (no drawing)      |
| `exchange_form.rs`                                                 | Exchange proposal form state                                     |
| `fog.rs`                                                           | Fog of war for the Band lens                                     |
| `view_preset.rs`                                                   | Map viewports                                                    |
| `ui/format.rs`                                                     | `LensView`: every own-polity figure goes through `Lens::present` |
| `ui/*_tab.rs`, `ui/map_view.rs`, `ui/*_screen.rs`, `ui/overlay.rs` | Drawing of each screen part                                      |
| `ui/text.rs`                                                       | Fixed UI strings (future localization)                           |

## Experience Labs

Each lab prototypes one design aspect ([Labs/README.md](./Labs/README.md)). Its model lives in `histsim_core::lab::<topic>` (UI-agnostic, unit-tested) and its screen in `histsim_lab::labs::<topic>`, so a lab model can later be promoted into the main simulation without the TUI.

```mermaid
classDiagram
  class App {
    labs: Vec~Box~dyn Lab~~
    open: Option~usize~
    lang: Lang
    handle_key()
    draw()
  }
  class Lab {
    <<trait>>
    id() title() summary()
    design_docs() keys()
    handle_key() advance() draw()
  }
  class LabModel["histsim_core::lab::topic model"]
  App o-- Lab : menu, Esc, F1, F2
  Lab <|.. HeritageLab
  Lab <|.. WarfareLab
  Lab <|.. OtherLabs["... 6 more labs"]
  HeritageLab --> LabModel : owns, steps, reads
```

| File (in `Crates/HistSimLab/src`) | Responsibility                                                                |
| --------------------------------- | ----------------------------------------------------------------------------- |
| `main.rs`                         | Terminal setup, optional `[lab] [seed]` arguments, input/draw loop            |
| `app.rs`                          | Launcher: menu, routing of keys, title bar, width-fitted footer, help overlay |
| `lab.rs`                          | The `Lab` trait and `PlaceholderLab`                                          |
| `i18n.rs`                         | `Lang` (English/Japanese) and `Lang::pick`                                    |
| `widgets.rs`                      | Shared bar and label helpers                                                  |
| `labs/mod.rs`                     | Lab registry in menu order                                                    |
| `labs/<topic>`                    | One lab's state wrapper and drawing; text tables for both languages           |

| Core module (`histsim_core::lab`) | Model                                                                                                                                  |
| --------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------- |
| `heritage`                        | Phonology, regular sound change, lexicon and gap filling, cuisine copy-mutate, tea-route demo                                          |
| `divergence`                      | 24 physical macro-regions, Malthusian and hazard dynamics, Monte Carlo, "why here?" decomposition                                      |
| `knowledge`                       | Knowledge graph with four components, discovery hazard, channel diffusion, carrier-based loss                                          |
| `culture`                         | Practice dials, transmission biases, contamination, support and preference-falsification cascade                                       |
| `allocation`                      | Reciprocity, redistribution and market solvers, report bias, dual-track and controlled prices                                          |
| `legal`                           | Clause ladders, archetype procedures with veto players, five stocks, enforcement and tension                                           |
| `warfare`                         | Cohesion battle resolver with pursuit, supply and command-delay campaign, Fearon bargaining                                            |
| `colony`                          | Light-lag messaging, relativistic voyages, charters, autonomy drift, interest-in-transit pricing                                       |
| `firm`                            | Organization stocks, five host-regime verb sets, ratchet, confiscation and raids, house continuity, same-seed host comparison          |
| `gateway`                         | Two-sided valuation of one basket, estimate noise shrinking with Knowledge of Partner, contamination, gains capture, scenario failures |
| `encounter`                       | Atlas data (archetypes, valuation classes, protocols), class matrix, band and gateway gating, channel simulation with failure hazard   |
| `regimes`                         | Complementary opposition, roving vs stationary bandit horizon, patronal defection cascade, commune exit under sharing                  |

Lab tests: model unit tests sit next to each core module; headless `TestBackend` tests are in `Crates/HistSimLab/tests/<topic>.rs` (rendering at several sizes, keys, Japanese, determinism).
