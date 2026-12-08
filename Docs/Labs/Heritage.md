# Heritage Lab: Language and Heritage

Run: `cargo run -p histsim_lab`, then open "Language and Heritage" (lab id `heritage`). Japanese version: [Heritage.ja.md](./Heritage.ja.md).

## Experience to check

> A Slavic-like language ends up in maize country, and the resulting dish is **not a taco** but something named from its own words, with a traceable etymology.

The lab lets the designer see that names, dishes and words are generated, regular and explainable ("why is it called that?"), and that the transplant mode (Replacement vs. Arrival) visibly changes how much the newcomers borrow.

## Design sections prototyped

- [LanguageAndHeritage.md](../Design/LanguageAndHeritage.md) §4.2 lexicon, §4.3 regular sound change (Poisson events, Neogrammarian regularity), §4.4 splits, §4.5 borrowing / calque / coinage / extension and "routes leave fingerprints" (tea), §5.1 practice copy-mutate, §6 nixtamalization and pellagra, §7 worked example (the "Slavic taco"), §8 transplant modes, §10 Heritage Codex.
- [CultureAndReligion.md](../Design/CultureAndReligion.md): practices as copy-mutated templates.

## Controls

| Key               | Action                                                                               |
| ----------------- | ------------------------------------------------------------------------------------ |
| `n` / `Space`     | Advance 1 / 10 generations (each language draws its own sound-change events)         |
| `s`               | Split the selected language; the daughter settles the nearest free region            |
| `m`               | Toggle transplant mode: Replacement or Arrival                                       |
| `t`               | Transplant the selected language into the Maize Valley using the current mode        |
| `c`               | Introduce the next unknown crop (maize, chili, cacao, bean) to the selected language |
| `l`               | Toggle nixtamalization (lime treatment) for the selected language                    |
| `r`               | Show or hide the tea-route demo                                                      |
| `Tab` / `z`       | Cycle the focused pane / zoom it                                                     |
| `Up` / `Down`     | Select a language in the tree                                                        |
| `[` / `]`         | Scroll the focused pane                                                              |
| `Esc`, `F1`, `F2` | Launcher: back, help, language                                                       |

Panes: language tree, lexicon comparison (proto vs. every language; color shows origin), event log, Heritage Codex. The header shows the generation, the mode and, in red, a pellagra warning with its cause.

## 5-minute play script

1. Press `Space` 5 times (50 generations). Read the log: each sound change (for example `k → č / _[i e]`) hits _every_ word that meets its context, and is logged with the generation. In the lexicon table, compare the `proto` column with Westic: the words have drifted regularly.
2. Press `s` twice, then `Space` 20 times. The daughters (Westic 2, Westic 3) now differ from each other because each drew its own changes. Move with `Up`/`Down`; the table shows the selected language's `proto` column.
3. Select Westic (top) and press `t` (mode Replacement). The newcomers replace the Valleyan speakers (shown with a dagger). Look at the log: the maize gap was filled by a route with reasons, for example `coinage 56% · extension 38% · borrowing 1%`. Contact 0.15, prestige 0.20 and purism 0.55 are the causes.
4. Read the Codex: the new dish is a compound of the language's own words for "maize" and "dumpling", with each part's etymology back to proto-forms (`*kire > čire (palatalization g12) > čir (final-vowel loss g30)`). It is not a taco: the heritage wrapping technique survived.
5. Press `c` three times (chili, cacao, bean). Notice which route each took. Press `Space` a few times: the red warning says maize without lime causes pellagra. Press `l`: the warning drops, the word for "lime" is gap-filled, and the dish becomes lime-treated.
6. Restart the launcher with the same seed (it is deterministic), select Westic, press `m` (Arrival) and `t`. Compare: borrowing dominates (contact 0.80, prestige 0.70), the technique may flip to the griddle, and lime is often found by the crisis-driven search.
7. Press `r`: the tea route. One concept, two word shapes (`ča` overland, `te` by sea).

## Model summary

- Proto-language: 5 vowels, 11 consonants drawn by seed, CV(C) syllables; 29 concepts (23 native, 6 new: maize, chili, cacao, bean, lime, tea) plus dish names.
- Sound change: catalog of 15 attested rules (lenition, palatalization, final-vowel loss, vowel shift, intervocalic voicing); events are Poisson per language (rate 0.05 per generation times a lineage factor). A rule is drawn only among rules that change at least one word, and applies to all words at once.
- Words keep their etymology: origin (inherited, borrowed, calque, compound, extension) plus every applied step with the generation.
- Gap filling: route weights `borrow = borrowability × contact × prestige × (1 − purism)`, `calque = purism × contact × 0.8`, `coinage = (0.3 + purism) × (1 − contact) × 0.9`, `extension = similarity × 0.5 × (1 − contact × prestige)`; the shares are logged. Loans are nativized to the recipient's inventory.
- Cuisine: a dish is (staple, technique, fillings, lime-treated). At the maize arrival the ancestral dish is copy-mutated (technique kept with probability 0.85 in Replacement and 0.35 in Arrival, otherwise the local griddle technique); its name is a compound of existing words and is itself subject to later sound change.
- Health: maize dependence grows by 0.04 per generation (cap 0.85); pellagra risk is dependence × 0.9 without lime and × 0.05 with it; after an outbreak a crisis-driven search finds lime with probability 0.12 × contact per generation.
- Tea route: the donor has a northern dialect (`t → č / _[i e]`, `e → a`) and a southern one; the overland recipient (has č) borrows `ča`, the maritime recipient borrows `te`. Reproducible by seed.

## Simplifications versus the design document

- 5 regions and at most 8 languages; splits are user-triggered (no automatic contact-graph clustering, no wave model or intelligibility score).
- Segments are letters with a handful of hand-written rules; no feature geometry, no analogy, no morphology, no tone.
- 29 concepts instead of 400-600; no concept replacement hazard or Swadesh-style retention.
- One donor language (Valleyan) for new crops; no pidgin, creolization, language shift or substrate toponyms.
- Cuisine has only two techniques and one staple swap; no canonization, rank-frequency, nor a convergent-dish list.
- No in-world knowledge versus chronicle split: the Codex shows the simulation's truth.

## Open questions for the play test

- Do the etymology chains feel explainable and satisfying, or is the vowel-shift churn noise? (Rates, rule weights.)
- Is the difference between Replacement and Arrival visible enough, or should Arrival also show language shift and creolization?
- Is the pellagra warning a clear teachable cause-and-effect, and is the crisis-driven discovery timing plausible?
- Should long compound names be shortened by the engine (clipping, haplology) to stay speakable?
- Do players want to rename or canonize a dish (see design §10.3 player authorship)?
