# Technology Lab (`knowledge`)

Japanese version: [Knowledge.ja.md](./Knowledge.ja.md)

## What it checks

The experience: **technology is not a tree I click; it is discovered where conditions make it likely, it spreads along contacts, it can be lost when a population is cut off, and I can see why it was discovered here.**

It prototypes [Technology.md](../Design/Technology.md): the knowledge graph (§3), the discovery hazard (§5), diffusion with leakage (§6), loss mechanisms (§7.2, carrier shortfall), regime research styles (§8) and meta-technologies (§9), and the fog of knowledge (awareness before know-how).

Run: `cargo run -p histsim_lab`, then open "Technology" (menu number 3). `Esc` returns, `F1` shows help, `F2` toggles English/Japanese.

## Model in one page

- 18 knowledge nodes (fire control, cordage, pottery, cultivation, irrigation, copper smelting, bronze, iron, numerals, writing, calendar, wheel, sail, mathematics, paper, printing, navigation, plough). Soft prerequisites carry weights (readiness `r = Π practice^weight`); hard prerequisites are physical (bronze needs copper and tin access, cultivation needs a domesticable grain, sail needs a coast).
- 5 polities (A is the player). The seed shuffles which physical setting (river valley, highlands, coast, steppe, island) each gets and perturbs sizes and channel leakage, so which polity leads varies by seed. No setting has a bonus beyond its resources.
- Each polity holds four components per node in [0, 1]: awareness, codified, tacit, embodied. Effective practice `= 0.60 tacit + 0.25 codified × literacy + 0.15 embodied`, and zero when a hard prerequisite is out of reach.
- Discovery hazard per step: `h = base × readiness × explorers^0.5 × network^0.25 × institution fit × existence proof × funding × hard-needs`. Every factor is shown in the Why panel and, for discoveries, in the log line.
- Maintenance: tacit knowledge needs carriers (workforce shared among active nodes, plus a share of carriers in connected polities). Below the required count the tacit level decays (Henrich-style loss); below 0.02 the practice vanishes. Codified and embodied components survive and allow slower relearning.
- Diffusion: along open channels with leakage. Awareness spreads first ("they have iron, we do not know how"), then codified knowledge (faster with literacy and printing), then tacit knowledge (slower, needs observability, absorptive capacity = readiness, and resource access). Resource access can come from trade with a neighbour.
- Research styles (band, tributary, market, planned, theocratic) change field fit, openness, decay, codification and specialist share.
- Meta-technologies: Writing raises codification and literacy (and institutions), Printing multiplies codification and codified transfer.
- Fog: other polities are seen only through your awareness. Nodes you do not know show as `???`; for known ones you see a coarse practice level, never carriers or hazards.

## Controls

| Key       | Action                                                                             |
| --------- | ---------------------------------------------------------------------------------- |
| Space     | Advance one step (100 years)                                                       |
| n         | Advance ten steps                                                                  |
| Up / Down | Select a node                                                                      |
| Tab       | Switch the viewed polity (Shift-Tab: back); other polities are shown through fog   |
| i         | Toggle isolation of the viewed polity (cuts all its channels)                      |
| p         | Plague in the viewed polity (population falls by 60%)                              |
| s         | Cycle the player's research style (institutions are disrupted)                     |
| f         | Fund the selected node (hazard ×3 for 10 steps; one unit per use, +1 per 10 steps) |
| w         | Toggle the Why panel and the polity info panel                                     |

List marks: `!` carrier shortage, `x` hard prerequisite out of reach, `$` funded.

## Suggested 5-minute play

1. Press `n` six times (about 600 years). Select nodes with Up/Down and watch the Why panel: try a node that is not yet discovered. Notice the factor breakdown, and the red line when a physical resource is missing. In the log, find a "discovered in ... h=0.0xx = ..." line.
2. Notice the `x` marks: some nodes are impossible for your polity however long you wait. Press Tab to look at neighbours. Notice that the nodes you do not know show as `???` and that rows light up only after an "awareness only" log line.
3. Press `n` until a neighbour has something you lack. Notice that awareness arrives first, then the tacit component bar grows slowly after a "acquires ... (tacit)" line. If a resource is needed (e.g. tin) notice that trade access can substitute for owning it.
4. Press `s` several times and step: notice that the Why panel's "institutions" factor and the openness values (`w`) change, and that a switch costs institutions.
5. Press `i` on your own polity, then `p`, then `n` several times. Notice the `!` marks, the "carriers fall short" warnings and then "lost its practice of ..." lines: tacit bars fall first, while codified and embodied bars stay. Press `i` again to reconnect and watch the knowledge return through diffusion or relearning.
6. Select an undiscovered node you can make, press `f`, and step ten times: compare its hazard with and without funding.
7. Switch language with `F2`.

## Simplifications versus the design document

- Abstract polities with fixed channels; no map, no migration or conquest transfer, no pops or institutions as objects.
- One scalar for population, workforce and specialization; carriers are a shared pool divided among active nodes.
- Soft prerequisites use a single product instead of a noisy-OR over path groups; the player-visible "trace" is the hazard factor list plus the origin line.
- The Palaeolithic exponent (explorers^0.5, network^0.25) and the other constants are illustrative, not calibrated to the historical dates in §10.
- Population growth depends only on cultivation, irrigation and plough; there are no other feedbacks from technology to the economy.
- Loss mechanisms: only carrier shortfall (§7.2); no institutional collapse, deliberate abandonment, obsolescence or complexity overload.
- Fog is applied to polity rows, the Why panel and the log; rumours do not yet carry distortion.

## Questions the play test should answer

- Is the cause chain (hazard factors, hard needs, carriers vs required) readable enough to explain "why here"?
- Does losing tacit knowledge under isolation feel plausible, or too fast, given that Tasmania is a contested case (Vaesen et al., 2016)?
- Is "awareness first" visible and useful, or is the player simply waiting for the bar?
- Do the research styles feel different within 5 minutes, or are the multipliers too subtle?
- Should funding cost something more concrete (population, trade goods) than an abstract unit?
- Is 100 years per step the right grain, and is a step count of about 150 enough for the first writing, bronze and printing?
