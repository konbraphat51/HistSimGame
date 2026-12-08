# Presentation Direction

> Design draft v0.2. Japanese version: [PresentationDirection.ja.md](./PresentationDirection.ja.md). Overview: [Overview.md](./Overview.md)

## 1. Purpose and Principles

This document sets the art, typography, color, audio and document direction for the eventual GUI and for the current terminal UI (TUI, ratatui; see [../Architecture.md](../Architecture.md)). Interaction design and screens are in [UserInterface.md](./UserInterface.md); this document covers how things _look, read and sound_.

Presentation is not decoration. Under the owner's priority order (**realism > immersion > plausibility > entertainment**), it is the layer through which the player experiences what a real decision-maker of that regime and era could know (P1), so it obeys four principles.

| #   | Principle                                       | Meaning                                                                                                                                                                                                           |
| --- | ----------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| V1  | **Presentation is information**                 | A map's style and content show what the polity's institutions can know. A band's sketch map is not a modern map with a filter on top.                                                                             |
| V2  | **Diegetic first, honest always**               | Prefer artifacts that exist in the world (tallies, ledgers, charts) over game chrome. Styling never implies more certainty than the underlying estimate has.                                                      |
| V3  | **The lens changes the senses, not just skins** | Typography, sound, pacing and voice change with the Governance Lens ([RegimeSystem.md](./RegimeSystem.md) §4), but through a shared, learnable structure so competence transfers (cognitive load; Sweller, 1988). |
| V4  | **Even-handed, consulted representation**       | No culture is shown through a single stereotype; sensitive subjects are shown through consequences; living communities are consulted (P6; §9).                                                                    |

## 2. Overall Pipeline

```mermaid
flowchart LR
  W["Simulation state<br/>(ground truth)"] --> K["Knowledge filter<br/>(InfoMode: what the lens can know, with noise)"]
  K --> M["Map and document generators<br/>(content from knowledge state)"]
  M --> S["Style skin<br/>(era × archetype × culture)"]
  S --> R["Renderer<br/>(TUI now; GUI later)"]
  K --> A["Audio director<br/>(soundscape and music cues)"]
  A --> R
```

The key rule: **styles never see ground truth**. The knowledge filter ([RegimeSystem.md](./RegimeSystem.md) §4 _Information_) produces the knowledge state; generators draw from it; skins only decide how it looks. This keeps presentation consistent with information honesty and makes the "Scholar's view" (§3.5) an explicit, labeled exception.

## 3. Cartography by Era

### 3.1 Approach — options

| Option | Description                                                                                                                                               | Realism | Immersion | Cost   | Verdict                       |
| ------ | --------------------------------------------------------------------------------------------------------------------------------------------------------- | ------- | --------- | ------ | ----------------------------- |
| A      | One modern basemap with overlays; era only changes colors                                                                                                 | Low     | Low       | Low    | Rejected                      |
| B      | Era-styled maps as _skins_ over true geometry                                                                                                             | Medium  | Medium    | Medium | Fallback / accessibility mode |
| **C**  | **Knowledge maps**: geometry and content are generated from what the polity knows (blanks, distortions, stale data), then styled in the era's conventions | High    | High      | High   | **Recommended**               |

**Recommendation: C**, with B available as the "Scholar's view" toggle. Maps have always been selective constructions that serve power (Harley, 1989; Wood, 1992; Monmonier, 1991), so a map that shows what the ruler's surveyors recorded _is_ the realistic map. Option C costs more because every map needs a knowledge model, but that model is the same one InfoMode already requires.

### 3.2 Style table

| Era                               | Mapping practice (grounding)                                                                                                                                                       | Visual language                                                                                                      | What the map shows (content rules)                                                                                                          |
| --------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------- |
| 0. Emergence and dispersal        | Oral and performed maps; wayfinding knowledge; sketch and carved representations (Lewis, 1998; Finney, 1994 on Pacific navigation; Meece, 2006 on the debated Çatalhöyük painting) | Hand-drawn, schematic, sparse; routes and sequences instead of areas; no borders; seasonal and relational annotation | Trails, camps, water, food seasons, rumor markers; **no territorial lines** (use soft use-areas); distances in days of travel               |
| 1. Neolithic and early complexity | Rock carvings, plot and settlement plans, first administrative diagrams                                                                                                            | Incised/ochre line work; schematic plans of fields and settlements                                                   | Fields, granaries, settlements, boundaries as places (stones, rivers), not lines                                                            |
| 2. Antiquity                      | Clay-tablet and papyrus plans, itineraries, graticules (Ptolemy), grid maps in China (Harley & Woodward, 1987)                                                                     | Stylized itineraries (stations along roads), world disk or road diagrams, administrative registers drawn as maps     | Roads and stations, provinces as lists, distances in stages; edges of the known world blank or annotated by hearsay                         |
| 3. Post-classical                 | Mappae mundi, Islamic geographers' maps, portolan charts (Campbell, 1987), Chinese and Korean world maps                                                                           | Illuminated or calligraphic; rhumb-line networks for sea; symbolic centrality of the home religion or court          | Coasts and ports for those with seafaring; interior vague; religious and dynastic centers enlarged                                          |
| 4. Early modern                   | Printed atlases and projections (Mercator, 1569), cadastral and military surveys, hand-colored engraving (Brotton, 2012)                                                           | Copperplate engraving, cartouches, rhumb lines receding; first formal borders on survey sheets                       | Mathematically consistent coastlines for surveyed areas; blank interiors; borders appear where treaties and surveys exist (Thongchai, 1994) |
| 5. Industrial                     | National topographic surveys, thematic maps (Snow's 1854 cholera map; Minard's 1869 march map), statistical atlases                                                                | Lithographic color; thematic overlays; flow maps; railway and telegraph lines                                        | Densely surveyed cores; colonial frontiers still thin; thematic layers (population density, trade) only where statistics exist              |
| 6. Modern and information         | GIS, remote sensing, choropleths, statistical agencies                                                                                                                             | Clean screen cartography with legends and uncertainty layers (Tufte, 1983; Harrower & Brewer, 2003)                  | Near-complete; layers with confidence; planned-economy lens shows report-based layers with confidence bands                                 |
| 7. Solar                          | Orbital mechanics diagrams, transfer-window plots, delta-v maps                                                                                                                    | Schematic orbital rings; time-axis diagrams; **light-lag rings** centered on the home world                          | Nodes, transfer windows, message latency; geography replaced by travel time and delta-v                                                     |
| 8. Interstellar                   | Star catalogs (Gaia DR3), light-cone and parallax uncertainty                                                                                                                      | Sparse star charts with **uncertainty volumes** for distance; time-stamped light-cone information                    | What each star looked like when the light left it (age shading); alien presence as inferred, not observed                                   |

**Content rules that apply to every era.**

- **Age of information** is visible: faded ink or stamp for old data (a provincial census from 40 years ago looks 40 years old).
- **Provenance tag** on hover: who reported it, how, and its estimated reliability.
- **Borders are late and political.** Before surveyed sovereignty, territory is shown as use-areas with soft gradients; hard lines appear when the polity's lens and technology produce them (Thongchai, 1994). This also avoids projecting modern nation-state geometry onto earlier eras.
- **Projection is part of the map's voice.** Era maps may use their own projection (e.g., a Mercator-like projection in early modern European maps). For statistical comparison the interface offers equal-area views in the Scholar's view, because Mercator distorts area (Monmonier, 1991).

### 3.3 TUI cartography

The TUI cannot do engraving, but it can follow the same logic with characters.

| Era band | TUI technique (ratatui)                                                                                                                                                                                   |
| -------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 0–1      | Sparse dot field (Braille canvas markers); route glyphs `·∙•`; no border lines; faint region shading                                                                                                      |
| 2–4      | `canvas::Map` coastlines drawn with a coarser resolution than the true data; border lines only for surveyed provinces; stale provinces dimmed or dotted; labels in a cursive-like style where fonts allow |
| 5–6      | Full `canvas::Map` at the best resolution; thematic overlays as colored cells; legend panel                                                                                                               |
| 7–8      | Orbital rings and star charts as dotted circles; light-lag rings; uncertainty shown as shaded radius                                                                                                      |

The TUI target terminal is Windows Terminal; layout assumes at least 100×30 cells, and every information channel has a text equivalent (§4.3).

### 3.4 GUI cartography (future)

Vector maps with era-specific "pigment and paper" textures; knowledge-driven generalization (less detail where unknown); a time-lapse slider showing how knowledge, not territory, changes; animated route lines for travel time. Assets are authored per era with shared geometry sources, so adding an era reuses the knowledge pipeline.

### 3.5 Scholar's view

A clearly labeled **non-diegetic** toggle shows true geometry and, where relevant, ground-truth values. It exists for accessibility (for example, equal-area comparisons for statistics) and for the _hindsight appendix_ of the Era Ledger ([ProgressionAndBalance.md](./ProgressionAndBalance.md) §4.1). Outside that appendix it is unavailable in strict-immersion mode and always marked with a distinct frame, so players do not confuse it with what their ruler could see.

## 4. Typography

### 4.1 Layered type system

| Layer                  | Use                             | Rule                                                                                                                                   |
| ---------------------- | ------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------- |
| **Functional UI**      | Menus, tooltips, tables, logs   | Neutral, highly legible sans-serif; wide script coverage (e.g., the Noto family covers Latin, CJK, Arabic, Devanagari and many others) |
| **Diegetic documents** | Ledgers, charters, reports (§5) | Period-evocative faces or hand-lettering for display text only; body text remains legible                                              |
| **Map labels**         | Place names                     | Era-appropriate lettering style; labels follow the labeling polity's script where it exists                                            |

Grounding: classic typographic practice on legibility and hierarchy (Bringhurst, 2004). Type choices must not harm readability for the sake of period mood: decoration lives in titles, initials and rules, never in body copy.

### 4.2 Scripts, names and calendars

- **Endonyms by default**, with exonyms in tooltips; a place name changes when its polity's language changes. Names follow the era (e.g., Japanese and Chinese place names are given in kanji with a reading aid in the Japanese UI).
- **Multi-script**: right-to-left (Arabic, Hebrew), vertical text (traditional Japanese/Chinese in diegetic documents), complex shaping scripts. The TUI handles wide characters explicitly (cell width) and falls back to transliteration when a terminal font lacks glyphs.
- **Calendars and dates**: each polity displays dates in its own system (reign years, regnal calendars, lunar-solar calendars), with a common reference date (BP before the Holocene; CE/BCE afterward) always available. The game clock remains continuous ([EraProgression.md](./EraProgression.md) §1).
- **Numerals**: functional UI uses locale numerals; diegetic documents may use period numerals with a tooltip for the value. Quantities respect info mode: where a ruler could not count, show words ("many", "a granary full") instead of numbers.

### 4.3 Accessibility

Minimum text size and contrast in both TUI and GUI; no color-only encoding (§6); screen-reader-friendly text log mirroring every notification; scalable text in GUI; localization-safe layouts (Japanese and English first, [../../CLAUDE.md](../../CLAUDE.md)); all in-UI text English by default with Japanese localization.

## 5. Diegetic Documents

Documents are how the player reads the world's information. Every document is **generated from the knowledge state** and carries an author, a date, and a reliability hint. Documents are _reconstructions_ in a modern design idiom, never forged facsimiles of real historical documents, and the Codex labels them so.

### 5.1 Document types

| Archetype / era        | Documents (grounding)                                                                                                            | Notes                                                                                                            |
| ---------------------- | -------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------- |
| Band                   | Campfire council scenes; shared stories; carved or painted marks; trail knowledge                                                | Spoken and remembered, not written; rumor entries tagged "told by"                                               |
| Chiefdom / early state | Tallies, tokens, early clay bookkeeping (Nissen, Damerow & Englund, 1993)                                                        | Accounting as the first legibility technology                                                                    |
| Tributary empire       | Household registers, cadastres, **knotted-cord records** where relevant (Urton, 2003), tribute lists, governors' memorials       | Showing the empire's legibility limits (Scott, 1998)                                                             |
| Feudal                 | Charters, oath records, obligations rolls, the Exchequer-style accounts (_Dialogus de Scaccario_, c. 1179), letters from vassals | Relationship-centric; seals and witnesses indicate trust                                                         |
| Early modern           | Bills of exchange, company ledgers, ship manifests, bullion accounts, newsletters                                                | Mercantile lens: commodity price lists                                                                           |
| Liberal capitalism     | Newspapers, central bank bulletins, budget statements, polls, dashboards                                                         | Rich and fast; also hype and noise                                                                               |
| Central planning       | Plan matrices, enterprise reports, material balances, party directives, inspection reports                                       | Same figures displayed with confidence bands; the _reported_ vs _audited_ distinction is visible in the document |
| Post-scarcity commons  | Assembly transcripts, rule-set diffs, steward audit logs                                                                         | Interface is a rule editor ([RegimeSystem.md](./RegimeSystem.md) §5.6)                                           |
| Space/interstellar     | Delayed messages with timestamps; charters; quorum signals                                                                       | The message's age is part of its content                                                                         |

### 5.2 Rules for documents

1. **Derivable**: every number or claim in a document must trace to a simulation state or estimator; no authored lies. Biases are the estimator's, not the writer's whim.
2. **Voice follows author**: a governor's memorial is flattering; an inspection report is hostile; a chronicler is retrospective. Authors have biases (see InfoMode) shown by a small "who wrote this" marker.
3. **Brevity**: documents are scannable first (key facts and trend), expandable second. Reading load is a cognitive-load cost (Sweller, 1988).
4. **No fake historical documents**: we never present text as an authentic historical quotation unless it is one with attribution; reconstructions are labeled. Real excerpts appear only in the Codex with references.
5. **Localizable**: English and Japanese versions, with voice tuned per lens (§7).

## 6. Color

### 6.1 Principles

- **Colors by pigment and ink, per era.** Earth pigments and charcoal for early eras; mineral pigments and ink wash for ancient and medieval manuscripts; limited-ink engraving plus hand color for early modern; lithographic color for the industrial era; full screen color for the modern era. This is a stylistic palette choice, not a claim about specific historical cultures' color preferences.
- **Semantic colors are universal and redundant.** Danger, warning, good and neutral states use color _plus_ icon, shape or text; this keeps the UI usable with color-vision deficiency. Qualitative polity colors use a color-vision-friendly palette (e.g., the Okabe–Ito palette) and pattern fills when many polities are shown.
- **Sequential and diverging data scales** use perceptually uniform, color-vision-safe scales (Harrower & Brewer, 2003; Crameri et al., 2020), not rainbow gradients.
- **No color-coded ethnic or religious identity.** Polity colors are assigned by the game and have no cultural meaning; avoid "red = communist" or "green = Islam" shorthand. Regime lens colors are accents of the lens panel, not ethnic markers.
- **Dark and light themes** for GUI; TUI supports truecolor, 256-color and 16-color fallbacks, and a monochrome mode.

### 6.2 TUI palette

Windows Terminal supports truecolor, but the default is a 16-color-safe palette, then upgrades. Panels use background tint and box-drawing weight (not color alone) to show importance. Map layers use at most 5 hues at once.

## 7. How Presentation Changes With the Regime Lens

The lens changes presentation along six channels. The shared structure (map left/center, "Why?" drawer, event log, Ledger access) remains constant; the lens swaps the _primary screen_, voice and sensory palette.

| Archetype             | Primary screen ([RegimeSystem.md](./RegimeSystem.md)) | Voice and pronouns                              | Pacing                                     | Sound                                                | Map style bias                         | Type / color accent                               |
| --------------------- | ----------------------------------------------------- | ----------------------------------------------- | ------------------------------------------ | ---------------------------------------------------- | -------------------------------------- | ------------------------------------------------- |
| Band                  | Campfire council + trail map                          | "We", inclusive; stories rather than reports    | Slow; generational leaps; ambient          | Fire, wind, voices, bone and wood instruments (§8)   | Sketch, route-based                    | Hand-lettered; earth tones                        |
| Tributary empire      | Granary ledger + legibility overlay                   | "The Throne" and formal address; annual reports | Annual rhythm; ceremonial pauses           | Bells, ritual chant, drums of state                  | Administrative maps; stale areas faded | Formal, regular script; vermilion and ink accents |
| Feudal                | Relationship graph                                    | "My lord" / personal; letters                   | Seasonal; life-cycle events                | Hall sounds, bells, liturgy                          | Mappae mundi-like; strong local detail | Manuscript hand; heraldic accents (generated)     |
| Liberal capitalism    | Market dashboard                                      | Neutral, analytic; press voice                  | Fast, continuous data                      | Office and street ambience; press and ticker rhythms | Thematic modern maps                   | Clean sans; restrained palette                    |
| Central planning      | Plan matrix (input–output table)                      | Directive; reports with caveats                 | Annual and five-year plan beats; campaigns | Loudspeaker and factory ambience; radio              | Report-based thematic maps with bands  | Condensed sans; flat color; stamps                |
| Post-scarcity commons | Rule editor                                           | Deliberative, plural                            | Deliberative cycles; long horizons         | Quiet, spatial sound; very sparse                    | Network diagrams                       | Clean, flexible; subdued                          |

**Transitions.** During a regime transition (dual power; [RegimeSystem.md](./RegimeSystem.md) §7), the presentation _blends_ rather than swaps: new documents begin to appear in the old UI, the sound palette cross-fades over the transition, and the advisor explains what changed. A hard skin swap would look like a theme change rather than a political one, and increases competence-loss anxiety ([Overview.md](./Overview.md) §8).

**Alternatives for lens-driven presentation:**

| Option | Description                                                                | Pros                              | Cons                                                     |
| ------ | -------------------------------------------------------------------------- | --------------------------------- | -------------------------------------------------------- |
| A      | One consistent UI for all lenses; only content changes                     | Low cost; consistent              | Weakens P1 and immersion                                 |
| B      | Fully different UI per lens                                                | Maximum identity                  | High cost; cognitive load on switching; hard to maintain |
| **C**  | **Shared frame + lens-specific primary screen, voice and sensory palette** | Identity with transferable skills | Needs a style system and design discipline               |

**Recommendation: C.**

## 8. Audio Direction

### 8.1 Principles

1. **Soundscape first, music second.** Acoustic ecology (Schafer, 1977) and the history of sound (Thompson, 2002) show that people live in soundscapes; the game's period feel comes more from ambient sound (wind, water, fire, crowds, bells, machinery) than from melody.
2. **Evidence-based palettes.** Instruments and timbres are chosen from archaeological and ethnomusicological evidence for the era and region (e.g., the early bone and ivory flutes of southwestern Germany, Conard, Malina & Münzel, 2009). Where evidence is absent (most prehistoric music), the soundtrack is **declared informed speculation** in the Codex, and never presented as a recording of the past.
3. **Avoid stereotype.** No "one scale per ethnicity" shortcuts and no generic "exotic" stingers; this is the sonic version of Orientalism (Said, 1978; Born & Hesmondhalgh, 2000). Each polity's palette derives from its region and era, and **changes with contact**: hybrid palettes appear along protocol borders, which makes cultural contamination audible ([InterRegimeExchange.md](./InterRegimeExchange.md) §8).
4. **Consultation and compensation.** Reconstructions and living traditions are developed with ethnomusicologists and tradition-bearers, with consent and fair credit; sacred or restricted music is not used (§9).
5. **Restraint.** Long silences and sparse events; music tied to the sim's state (tension, season, crisis) but never constantly dramatic. Game audio design practice (Collins, 2008) supports adaptive, state-driven audio.

### 8.2 Era soundscapes (sketch)

| Era band                           | Ambient layer                                                    | Musical layer                                                                                             | Notes                                                                                                                                         |
| ---------------------------------- | ---------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------- |
| 0 (emergence / dispersal)          | Biome-specific wildlife, weather, fire, human voices             | Voice, percussion on natural materials, early wind instruments (flutes)                                   | Silence is an instrument; no "tribal drum" cliché; avoid applying one living culture's sound to a prehistoric one                             |
| 1–2 (Neolithic, antiquity)         | Fields, livestock, markets, rivers, workshops                    | Region-specific lyres, harps, pipes, bells (e.g., ancient bronze bell sets in East Asia)                  | Palettes by region, not by "civilization"                                                                                                     |
| 3–4 (post-classical, early modern) | Towns, ports, bells, ships' timbers; caravanserai and bazaar     | Liturgical and court traditions; regional folk; early polyphony in Europe, maqam traditions, gagaku, etc. | Avoid collapsing traditions; credit regions                                                                                                   |
| 5–6 (industrial, modern)           | Factories, rail, telegraph, radio static, urban crowds           | Recorded-music era: regional popular and art music; radio as a diegetic medium                            | Recording technology introduces mass-media sound; each polity's radio sound reflects its lens                                                 |
| 7–8 (solar, interstellar)          | Interior hum, life support, silence outside; message delay tones | Sparse, textural; human and hybrid traditions                                                             | Vacuum is silent: external events appear as instrument readings, not explosions                                                               |
| Alien                              | Generated from alien biology parameters                          | Not human music                                                                                           | Rule-based synthesis from body/habitat parameters ([SpaceAndXenology.md](./SpaceAndXenology.md)); no references to existing fictional species |

### 8.3 Interface sounds and TUI

UI feedback is quiet and diegetic where possible (a stylus, a stamp, a bell) rather than game-like chimes. The TUI is silent by default; an optional terminal bell for critical alerts is off by default. Audio is a later GUI feature; accessibility requirements (captions for sound events, visual equivalents of audio alerts, volume per channel, mono mix) apply from the first audio build.

**Alternatives for music production:**

| Option | Description                                                                          | Pros                           | Cons                                        |
| ------ | ------------------------------------------------------------------------------------ | ------------------------------ | ------------------------------------------- |
| A      | Fully composed linear tracks                                                         | Highest quality per piece      | Static; poor fit to long, variable timeline |
| B      | Fully procedural                                                                     | Infinite variety; state-driven | Risk of generic, stereotype-prone output    |
| **C**  | **Composed adaptive stems with consultant-reviewed palettes + procedural variation** | Quality and adaptivity         | Production cost                             |

**Recommendation: C.**

## 9. Cultural Sensitivity in Visual Representation

### 9.1 Principles

1. **Diversity within, not one image per culture.** Each culture has multiple visual registers (urban, rural, elite, popular); no single symbol stands for it.
2. **Avoid the colonial gaze.** Early maps and images were produced by those with power (Harley, 1989). Where possible, use the visual conventions of the polity itself (e.g., indigenous mapping traditions; Lewis, 1998) and credit them. Games frequently reproduce colonial perspectives unless they are consciously countered (Ford, 2016; Mukherjee, 2018).
3. **Do not treat living peoples as "living fossils".** Contemporary hunter-gatherers are not relics of the Paleolithic (Headland & Reid, 1989; Wolf, 1982; Graeber & Wengrow, 2021). Band-era visuals are _not_ modeled on any one living people's dress or ritual, and are drawn from archaeological evidence at the scale of generalized material culture.
4. **Atrocity through consequence.** Slavery, genocide and colonial violence are shown through registers, demographic curves, documents, silences and consequences, not through graphic imagery and never through a "gamified" interface; this follows the content policy in [Overview.md](./Overview.md) §10.
5. **Consult.** A Cultural Review process involves scholars and, for living communities, community representatives. The process and its budget are part of production, not an afterthought; where the community prefers non-depiction, we do not depict ([EvaluationPlan.md](./EvaluationPlan.md) §8).

### 9.2 Risk categories and rules

| Category                          | Risk                                                                                                   | Rule                                                                                                                                                         |
| --------------------------------- | ------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| People depiction                  | Skin tone, features and costume stereotypes (Šisler, 2008; Fickle, 2019)                               | Prefer places, objects and documents to portraits; leader avatars are optional and non-portrait; if people are shown, diversity within groups, no caricature |
| Religious imagery                 | Some traditions restrict depicting persons or deities                                                  | Use aniconic or abstract forms where required; never use sacred imagery as decoration                                                                        |
| Sacred or restricted knowledge    | Funerary, ceremonial or restricted images and names (some communities restrict images of the deceased) | Consult; avoid by default; if used, with permission and credit                                                                                               |
| Symbols and emblems               | Hate-associated or legally restricted symbols; ambiguous ancient symbols                               | Do not auto-generate emblems from such motifs; heraldry/emblem generation uses a vetted motif library; special review for historically polysemous symbols    |
| Flags and heraldry                | Anachronism, implying modern nations                                                                   | No modern flags before they existed; polity emblems are generated and distinct from real flags                                                               |
| Maps and borders                  | Contested borders and names today                                                                      | Show the knowledge of the viewing polity; place names in endonym + exonym; contested modern borders are not drawn as authoritative before they existed       |
| Architecture and material culture | One building stands for a civilization                                                                 | Regional and period variety; ordinary buildings, not only monuments                                                                                          |
| Language and scripts              | Fake or decorative scripts that imitate real ones                                                      | Use real scripts only where meaningful; otherwise neutral glyphs; never pseudo-scripts that mimic a real writing system                                      |
| Atrocity and suffering            | Voyeurism or trivialization                                                                            | Consequence-based; content notes; no optimization UI; no gratuitous imagery                                                                                  |

### 9.3 Process

1. Each asset family has a **provenance note** (sources and reviewers) in the Codex.
2. A **sensitivity checklist** is part of asset review; issues block release.
3. Reviews for era-specific material involve specialists (historians, archaeologists, art historians, ethnomusicologists) and, for living communities, community advisors, per [EvaluationPlan.md](./EvaluationPlan.md) §8.
4. Content notes and settings let players adjust the explicitness of depicted consequences (never removing them from the record).
5. Age-rating requirements are respected per region; Japanese and English localization teams review tone and terminology.

## 10. Implementation Notes

- **Style system**: skins are data (palette, type, texture, sound set) keyed by `(era, archetype, culture)`, so adding an era does not require code changes. The TUI uses a theme struct consumed by ratatui widgets; a headless snapshot test (`TestBackend`) checks that each lens produces its primary screen and that information-honesty rules hold (for example, no numeric values appear where the lens should show qualitative wording).
- **Asset provenance** is tracked in a manifest used by the Codex.
- **Localization**: strings are keys; Japanese and English ship together. Typography and line-breaking rules for Japanese (kinsoku) are part of the UI layer.
- **Performance**: knowledge maps are cached and regenerated when the knowledge state changes, not per frame.

## 11. Interactions with Other Documents

| Document                                               | Interaction                                                                    |
| ------------------------------------------------------ | ------------------------------------------------------------------------------ |
| [RegimeSystem.md](./RegimeSystem.md)                   | Lens slots drive primary screens, voice and pacing                             |
| [UserInterface.md](./UserInterface.md)                 | Screens, controls and accessibility, using the styles defined here             |
| [EventsAndNarrative.md](./EventsAndNarrative.md)       | Voice and text of documents and event cards                                    |
| [CultureAndReligion.md](./CultureAndReligion.md)       | Visual and sonic identity of cultures; contamination reflected in presentation |
| [MapAndPopulation.md](./MapAndPopulation.md)           | Geometry and knowledge states                                                  |
| [ProgressionAndBalance.md](./ProgressionAndBalance.md) | Era Ledger and hindsight appendix presentation                                 |
| [EvaluationPlan.md](./EvaluationPlan.md)               | Studies on perceived distinctiveness; cultural review                          |
| [SpaceAndXenology.md](./SpaceAndXenology.md)           | Orbital charts, alien audio                                                    |

## 12. Realism vs. Abstraction

| Where we abstract                             | Why                                                                                                                            |
| --------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------ |
| Knowledge maps generated procedurally         | No surviving map exists for most times and places; generation follows the conventions of the practice, not a specific artifact |
| Era styles as families, not specific cultures | A single "medieval" look would erase variety; styles are parameterized by region and period                                    |
| Prehistoric music and sound                   | Almost no direct evidence; labeled informed speculation                                                                        |
| Diegetic documents as reconstructions         | Authentic facsimiles would require copyrighted/limited sources and risk misleading                                             |
| Scholar's view                                | Accessibility and hindsight require true geometry; marked as non-diegetic                                                      |
| Reduced detail in TUI                         | Character cells cannot express engraving; the logic of knowledge and uncertainty is retained                                   |

## 13. Proposed Changes to Existing Docs

- [RegimeSystem.md](./RegimeSystem.md) §4: add _Presentation voice_ (voice, pacing, sensory palette) as part of the UI paradigm slot, or a ninth slot.
- [Overview.md](./Overview.md) §5: mention knowledge maps (era-appropriate cartography) as part of the map approach.
- [Architecture.md](../Architecture.md): add the knowledge filter → generator → skin pipeline (§2) to the UI crate description.

## 14. Open Questions

1. How much of the Scholar's view should be available in strict-immersion mode? (Leaning: only in the hindsight appendix and for accessibility, with a clear frame.)
2. Do we ship leader portraits at all? (Leaning: no; symbolic seats and objects instead.)
3. How do we budget cultural review and consultant fees early enough to affect asset design rather than just audit it?
4. Which Japanese typographic conventions (vertical documents, furigana) are worth supporting in the TUI?
