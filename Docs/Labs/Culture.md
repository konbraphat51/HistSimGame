# Lab: Culture and Religion

Launch: `cargo run -p histsim_lab`, then open "Culture and Religion" (lab id `culture`). F2 switches English/Japanese.

## What experience it checks

> Culture is a distribution over pops, not a label. It drifts through conformist and prestige transmission. Contact with a foreign regime contaminates practices depending on receptiveness. Propaganda buys reported support but accumulates credibility debt, and the gap between reported and true support can suddenly collapse (a revolutionary cascade).

Design sections prototyped:

- [CultureAndReligion.md](../Design/CultureAndReligion.md) §2.2 (practice dials as mean and spread), §4.1 (conformist, prestige, content bias), §10 (receptiveness chi, backlash), §12 (propaganda credibility, preference falsification), §14 (diffuse versus specific support).
- [InterRegimeExchange.md](../Design/InterRegimeExchange.md) §4 (contamination scaled by receptiveness).

## Controls

| Key        | Action                                                                          |
| ---------- | ------------------------------------------------------------------------------- |
| Space / g  | Advance 1 year / 5 years                                                        |
| Up / Down  | Select pop                                                                      |
| Left/Right | Select practice axis (histogram and cause breakdown follow)                     |
| p          | Propaganda campaign on/off                                                      |
| r / R      | Repression level +1 / -1 (0 to 5); this sets the fear of speaking out           |
| t / T      | Trade intensity with the foreign regime +1 / -1 (0 to 10)                       |
| x          | Economic shock (decays over about 10 years; hits vulnerable pops hardest)       |
| v          | Commission a survey (3-year cooldown); shows a noisy estimate of true support   |
| e          | Elite conversion: the court elite imitates the foreign regime (prestige vector) |
| c / C, b/B | Conformity bias + / -, prestige bias + / -                                      |
| F2, Esc    | Language, back to menu (reserved by the launcher)                               |

## Screen guide

- **Pop table**: ten pops (court elite, clergy, artisans, farmers, villagers, port merchants, dockers, frontier herders and settlers, highland clans), each with a bar per practice axis (kin obligation, market acceptance, religious practice, hierarchy acceptance, individualism), identity salience ("Id"), reported support, and "True?" (estimated true support). The yellow column is the selected axis. A red `!` after reported support marks a pop that has dropped its falsification and speaks openly. A `?` after the true column means "no survey, this is just the reported value".
- **Why lines** (under the table): last year's change of the selected pop and axis, split into conformist, prestige, content, drift and contact; and the receptiveness chi of that pop with all factors (openness, identity, distance to the foreign profile, elite alignment).
- **Distribution**: sparkline of the selected pop (yellow) and of the whole society (cyan) on the selected axis. `◆` is the home regime's expected practice, `▲` the foreign regime's. The spread is not constant: conformity narrows it, contact and drift widen it.
- **Gauges**: reported support with the falsification pressure that inflates it; true support (grey `est.=rep.` until a survey, green with the survey year and respondent honesty after); credibility with its debt; open dissent with the current cost of speaking; control state and parameters.
- **Event log** (newest first): every event carries its numbers, for example a cascade states fear, credibility debt and shock.

## Suggested 5-minute play script

1. **Culture is a distribution (1 min).** Press `Right` until Market is selected, then `Down` to Port merchants. Compare the yellow (pop) and cyan (all) sparklines and the `◆`/`▲` markers: the port is far from the regime ideal and near the foreign profile. Press `g` three times with trade 0. Notice that the pops barely move (conformity and content bias hold them), while spread and means jitter by drift.
2. **Contamination (1.5 min).** Press `t` five times and `g` several times. Notice that merchants and dockers (high openness, low identity salience) move toward the foreign profile first; highland clans and clergy barely move (read their chi in the why line). Notice "Nativist backlash" events: identity salience (Id) rises where contamination is fastest, which lowers chi and slows the flow. Press `e` and keep stepping: the elite converts first, then the prestige term in the why line pulls farmers along. Press `c` to raise conformity and see how it slows both.
3. **Fit costs support (30 s).** Contamination makes the port pops fit the regime worse, so their true support falls even though trade raises their welfare. Compare with the elite, which gains in fashion but loses fit.
4. **Propaganda and falsification (1.5 min).** Press `T` until trade is 0, then `p` and `r` three times (repression 5/5). Step with `g` a few times. Notice reported support rising to about 85% while true support is hidden: the "True?" column is grey and equals reported. Press `v`: the survey is noisy and only about 40% honest under this fear, so it also misleads. Credibility drifts down and debt grows because claims contradict lived experience.
5. **The cascade (1 min).** Press `x` and then Space. Notice that reported support collapses in a single year (for example 85% to 48%) while true support only fell by about 25 points; the log explains the cause (fear hid discontent, debt and shock lowered the cost of speaking, then pops revealed in rounds). Press `v` after the collapse and compare. Repeat with repression at 0 and propaganda off, then press `x`: support falls but there is no sudden jump, only gradual open dissent.

## Model simplifications versus the design doc

- Five of the twelve dials; ten pops; one foreign regime; one elite pop acts as the only prestige source (design: prestige is a function of success and deference per model).
- Conformist bias is applied to dial means (a pull toward the regional mean plus a cubic amplification term), not to variant frequencies. Success bias and the vertical/oblique/horizontal route split are not modelled; the oblique route (schools, clergy) is absent.
- Language distance `d_L` and homophily are omitted from chi; the distance factor uses practice distance to the foreign profile instead. The factor `x2` normalizes chi so a typical open pop has chi near 1.
- Religion is only an observance axis; no doctrines, institutions, schism or secularization.
- Legitimacy is a single support number per pop (welfare, practice-regime fit, a diffuse-support constant, plus a propaganda persuasion term); Weber's four types and the diffuse/specific reservoir dynamics are not separated.
- Credibility follows `cr' = cr - gamma * gap` with recovery by abstaining; verified success adds a small term.
- Preference falsification uses a one-shot Granovetter threshold iteration per year: pops reveal when grievance exceeds `0.45 * fear * (1 - 0.9 * revealed share) * (1 - 0.5 * debt)`. There is no separate coordination filter (King, Pan and Roberts) and no repression response to open dissent.
- The survey's honesty (`1 - 0.6 * fear`) is a lab device.
- All constants are tuned for play, not calibrated.

## Open questions the play test should answer

- Is the reported/true gap readable enough that the cascade feels like a "surprise with a visible trace" rather than an arbitrary event?
- Should the player see contamination per pop as raw dial bars, or only through lens-style summaries (design §16)?
- Does backlash (salience rise) feel like a plausible brake or like a rubber band? Should it spawn an actual movement with its own program?
- Is a survey that is itself corrupted by fear a satisfying information tool, or should other tools exist (informants, tax receipts, flight)?
- Should elite conversion have a cost (elite legitimacy, factional backlash) beyond lost fit?
- Does the Granovetter cascade need heterogeneous thresholds beyond grievance (network position, organization), and where do media technology (`mu_m`) and organization enter?
