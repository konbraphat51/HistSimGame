# Era Details: Situations, Bookmarks, Constraints and the Open Future

> Design draft v0.2. Japanese version: [EraDetails.ja.md](./EraDetails.ja.md). Overview: [Overview.md](./Overview.md)

This document expands each era of [EraProgression.md](./EraProgression.md) (0 Emergence and dispersal … 8 Interstellar) into a playable specification. It follows the owner's design priority: **realism > immersion > plausibility > entertainment**. Space and alien eras are specified further in [SpaceAndXenology.md](./SpaceAndXenology.md); language and heritage generation in [LanguageAndHeritage.md](./LanguageAndHeritage.md); regimes in [RegimeSystem.md](./RegimeSystem.md) and (planned) [ArchetypeCatalog.md](./ArchetypeCatalog.md); simulation in [CoreSimulation.md](./CoreSimulation.md), [Economy.md](./Economy.md), [MapAndPopulation.md](./MapAndPopulation.md), [Technology.md](./Technology.md), [CultureAndReligion.md](./CultureAndReligion.md), [WarAndDiplomacy.md](./WarAndDiplomacy.md); events in [EventsAndNarrative.md](./EventsAndNarrative.md); pacing in [ProgressionAndBalance.md](./ProgressionAndBalance.md).

## 1. Cross-Era Mechanisms

### 1.0 Historical mode vs. emergent mode

Two modes run on the same engine. **Historical bookmarks** start from reconstructed real states and therefore _reproduce_ real outcomes' initial conditions (real polities, languages, institutions); what happens next is simulated, not scripted. **Emergent mode** (a world generated from physical inputs, or a player's own saved emergent world used as a bookmark) has **no hand-placed regional advantages**: which regions farm first, industrialize or lead is a result of geography, climate, biology and contingency ([GeographyAndDivergence.md](./GeographyAndDivergence.md); languages and cultures in [LanguageAndHeritage.md](./LanguageAndHeritage.md)). Wherever this document names a real region as first or leading (e.g. "Britain industrializes first"), read it as **what the historical bookmark reproduces**, not as a rule of the engine.

### 1.1 Per-era template

Every era section below answers the same ten questions: (1) real situation, (2) bookmarks, (3) what the player decides, (4) era-specific mechanics and constraints, (5) dominant archetypes and protocols, (6) signature crises, (7) soft transition trigger, (8) time resolution and session target, (9) counterfactual space, (10) what the player is _allowed to know_.

### 1.2 Soft era boundaries: the Era Readiness vector

Eras are not global switches (P3, P4). Each polity _p_ carries an **Era Readiness** vector **ε_p** with three measurable components; the polity's _local era_ is derived from it with hysteresis, and the world runs at the finest resolution any **player-controlled** polity (or a polity in active contact with one) currently needs.

| Component                 | Symbol | Real quantity                                                                                                           | Grounding                                 |
| ------------------------- | ------ | ----------------------------------------------------------------------------------------------------------------------- | ----------------------------------------- |
| Energy capture per capita | E      | kcal/person/day: c. 2,000–5,000 foragers, c. 12,000 early farming, c. 26,000 advanced agrarian, 77,000+ industrial      | Cook (1971); Morris (2013); Smil (2017)   |
| Information technology    | I      | Highest active meta-technology: oral → writing → printing → telegraph → computing → AI (see Technology.md)              | Scott (1998) on legibility; Medina (2011) |
| Social scale / complexity | C      | First principal component of Seshat complexity variables (polity population, territory, hierarchy levels, institutions) | Turchin et al. (2018)                     |

Local era = argmax over eras of a membership function over (E, I, C); a switch needs the challenger era's membership to exceed the current one by margin _h_ for _T_ ticks (same hysteresis pattern as archetype lenses in [RegimeSystem.md](./RegimeSystem.md) §3). Consequences of a switch are **not** a pop-up: the polity's tick length, available verbs for law and statistics, and map unit (eco-cell → province) change, and an advisor explains what changed ("Why am I now seeing monthly reports?").

Alternatives for era assignment:

| Option | Description                                              | Pros                                    | Cons                                                        |
| ------ | -------------------------------------------------------- | --------------------------------------- | ----------------------------------------------------------- |
| A      | Global calendar date decides the era                     | Trivial                                 | Teleological; Tasmania in 1800 is not "industrial"          |
| B      | Technology-tree milestones decide                        | Familiar                                | Tree gating with no historical analogue; violates P3        |
| **C**  | Measured readiness (E, I, C) with hysteresis, per polity | Grounded in real quantities; soft edges | Needs calibration; edge cases (Gulf states, isolated bands) |

**Recommendation: C.** It is the only option that is honest to uneven development (Gerschenkron, 1962). Edge case: a band in contact with a steam-age power is run at the **finer tick of the interacting pair for the shared border only**; its internal simulation stays coarse (level-of-detail rule in [MapAndPopulation.md](./MapAndPopulation.md)).

### 1.3 Time resolution, sessions and pacing

Targets restate [EraProgression.md](./EraProgression.md) §1 and add **sub-tick events**: war, plague and market panic can open a short "fine-resolution window" (days) inside a coarse tick without changing the era.

| Era | Base tick                                    | Fine window (examples)            | Decisions per hour (target) | Session target |
| --- | -------------------------------------------- | --------------------------------- | --------------------------- | -------------- |
| 0   | 1,000 → 100 yr; season in contact encounters | Aggregation camp, first meeting   | 5–10 (few, weighty)         | 1–2 h          |
| 1   | 10 yr; generation                            | Harvest failure, flood year       | 6–12                        | 2–3 h          |
| 2   | 1 yr                                         | Battle campaign (weeks), siege    | 10–20                       | ~10 h          |
| 3   | 1 month                                      | Campaign, pandemic wave           | 15–30                       | ~10 h          |
| 4   | 1 month                                      | Naval campaign, financial bubble  | 15–30                       | ~10 h          |
| 5   | 1 week → 1 day                               | Mobilization, crisis diplomacy    | 20–40                       | ~10 h          |
| 6   | 1 day                                        | Missile crisis, market crash      | 20–40                       | ~10 h          |
| 7   | 1 day (delay-aware)                          | Launch window, orbital engagement | 15–30                       | ~10 h          |
| 8   | 1 month (delay-aware)                        | Contact event                     | 10–20                       | ~10 h          |

Session length is a target for one _bookmark_ (a self-contained scenario with its own goals), not a mandatory run; the continuous campaign chains bookmarks.

### 1.4 Bookmarks

A **bookmark** is a dated start state: map, polity list with regime vectors, pops, goods stocks, technologies, relations, plus a **Situation Card** (real background, why this start is interesting, known unknowns). Calibration data: HYDE 3.2 (Klein Goldewijk et al., 2017) for population and land use, Seshat (Turchin et al., 2015) for polity attributes, Maddison Project (Bolt & van Zanden, 2014) from the 19th century. Before reliable data, state values are **reconstructions with explicit ranges**, shown to the developer-facing editor and (when the player may know them) to the player as ranges. Each bookmark lists fidelity grade: _Reconstructed_ (documented), _Inferred_ (modelled from proxies), _Procedural_ (generated).

### 1.5 Counterfactual space: three tiers

| Tier                           | Contents                                                                                                                   | Counterfactual treatment                                                    |
| ------------------------------ | -------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------- |
| **Fixed** (geography, biology) | Plate geography, climate forcing (orbital, volcanic), species ranges, disease ecology, resource geology (coal, ore, ports) | Not editable in historical mode; only changeable in "Alternate World" setup |
| **Constrained**                | Diffusion speeds, crop packages and their latitude limits, domesticable species, transport costs, demographic limits       | Can vary within physically plausible ranges; the engine reports the cost    |
| **Free**                       | Institutions, alliances, wars, rulers' choices, religion's course, laws                                                    | Fully open; outcomes follow the models                                      |

The player-visible rule: "history may differ wherever the _Free_ tier decides; the _Fixed_ tier bends it" (Diamond, 1997; Ashraf & Galor, 2011; Nunn & Puga, 2012). **Plausibility check:** a counterfactual outcome (e.g., an industrial Song China) is accepted by the engine if it traces back to Free/Constrained variables; the post-hoc **Why-trace** (see [EventsAndNarrative.md](./EventsAndNarrative.md)) lists them and flags Fixed-tier obstacles that were overcome (e.g., "coal fields lay 1,000 km from the Yangtze delta; transport cost made them uneconomic until the canal/rail change at turn X").

### 1.6 Language and heritage across eras

Details of the engine are in [LanguageAndHeritage.md](./LanguageAndHeritage.md); the era-specific consequences are fixed here.

- **(a) From 300,000 BP, no real language family exists in the game.** Real families (Niger-Congo, Afroasiatic, Indo-European, Sino-Tibetan ...) cannot be traced back that far by the comparative method (reconstruction is generally accepted only to a depth of c. 6,000–10,000 years; Nichols, 1992), and no scholarship can say what the first _Homo sapiens_ spoke. The game says so on the Situation Card: **all languages in Eras 0–1 are procedurally generated**, with phonology, lexicon and grammar drift driven by population splits, contact and isolation. Names of regions, peoples and foods in these eras are generated, not historical.
- **(b) Later bookmarks are seeded with real reconstructed proto-languages and real cultures where scholarship allows.** Examples: **Proto-Indo-European** (c. 4500–2500 BCE, Pontic–Caspian steppe, Yamnaya/Corded Ware dispersals; Haak et al., 2015; Anthony, 2007), **Proto-Slavic** (c. 500 CE onward expansion; late period c. 1000 CE), Proto-Bantu (c. 3000–1000 BCE, Cameroon–Nigeria borderland), Proto-Austronesian (c. 3500 BCE, Taiwan), Proto-Sino-Tibetan (disputed; shown as an uncertainty band), Proto-Uralic, Proto-Semitic. Each seed carries a **confidence grade** (consensus / disputed / speculative). Descendants of a migrating lineage inherit the seed's lexicon and morphology and evolve it by the engine, so a lineage's words travel with its people (e.g., a Slavic-speaking lineage settling elsewhere yields place names and food names built from Slavic roots).
- **(c) Transplant mode (counterfactual setup).** Before a bookmark starts, the scenario editor may **move a real culture/language lineage** to a different location and date (e.g., a Slavic-speaking lineage placed in the Valley of Mexico c. 500 CE; the Polynesian voyaging lineage placed on the Atlantic coast). The transplanted lineage keeps its seed language, its material culture package, domestic species and regime vector, but must obey the Fixed tier: crops not suited to the new climate fail, local diseases act on it, and the host ecology decides what dishes become possible. Emergent artifacts (a maize-flatbread dish; its name from Slavic roots) are generated by the engine and tagged **"Counterfactual (Transplant)"** in every UI surface and in the Ledger. Transplant games are excluded from historical-fidelity leaderboards and flagged in saves. Alternatives:

| Option | Description                                          | Pros                          | Cons                                           |
| ------ | ---------------------------------------------------- | ----------------------------- | ---------------------------------------------- |
| A      | Swap names only (cosmetic skin)                      | Cheap                         | Not emergent; mislabels what is generated      |
| **B**  | Transplant a lineage; engine derives everything else | Emergent, causal, inspectable | Needs language/artifact engine; scholar review |
| C      | Free-form fantasy cultures                           | Maximum freedom               | Not grounded; violates P5                      |

**Recommendation: B**, shipped with a visible "Counterfactual" watermark and Why-trace for every derived artifact (for the dish: cooking technology, host crop, regional ingredient, contact history, naming rule).

## 2. Era 0 — Emergence and Dispersal (300,000–12,000 BP)

**Real situation.** Early _Homo sapiens_ fossils at Jebel Irhoud (c. 300 ka; Hublin et al., 2017) coexist with other hominins: Neanderthals (Europe/West Asia), Denisovans (Asia), _H. floresiensis_, _H. naledi_ and others. Climate swings in glacial cycles; Marine Isotope Stage 5e (c. 130–115 ka) was warmer with sea level above today's; the Last Glacial Maximum (c. 26–19 ka) lowered sea level by c. 120 m and opened Beringia, Sunda and Sahul shelves (Lambeck et al., 2014; Clark et al., 2009). Early out-of-Africa traces (Misliya, c. 180 ka; Hershkovitz et al., 2018) did not necessarily persist; the main dispersal outside Africa is dated c. 70–50 ka, with admixture with Neanderthals (Green et al., 2010) and Denisovans. Australia was reached ≥ 50 ka (earlier dates debated); the Americas by c. 23–15 ka (the White Sands footprint dating, Bennett et al., 2021, is debated). Megafaunal extinctions follow human arrival in several regions, with climate also implicated. Global population was in the low millions at the end of the era (HYDE begins at 10,000 BCE with c. 4 million).

**Bookmarks.**

| Date         | Setting                                            | Why interesting                                                             | Polities                                           |
| ------------ | -------------------------------------------------- | --------------------------------------------------------------------------- | -------------------------------------------------- |
| 300,000 BP   | North/West Africa mosaic                           | Origin; tiny effective population; many hominins                            | 20–40 bands, one "player band"; archaic neighbours |
| c. 70,000 BP | East Africa / Arabia gateway                       | The dispersal bottleneck; Red Sea crossing at low sea level (route debated) | 10–30 bands; Neanderthal and Denisovan groups      |
| c. 45,000 BP | Europe or Sunda/Sahul                              | Contact with Neanderthals; first sea crossings to Sahul                     | Bands and archaic groups                           |
| c. 20,000 BP | LGM refugia (Iberia, Beringia edge, Sahul, Africa) | Population squeezed into refugia; Beringian standstill hypothesis           | Bands in refugia                                   |
| c. 13,000 BP | Americas or Levant                                 | Peopling of the Americas; Natufian sedentism approaches                     | Bands; early sedentary foragers                    |

**Player decisions.** Move camp or stay (marginal value rule, Charnov, 1976); split or fuse the band (fission–fusion, Hill et al., 2011); which hunting or gathering targets; fire management; exchange partners and gift obligations (hxaro-like networks; Wiessner, 2002); intermarriage with neighbours (or with archaic humans, where biologically possible); ritual aggregation; how to deal with an over-dominant member (leveling; Boehm, 1999). The player _proposes_; the group decides (agency currency: consensus).

**Mechanics and constraints.**

- **Dynamic coastlines** from the sea-level curve; shelves flood or emerge; eco-cell biomes follow a climate reconstruction.
- **Other hominins** as non-player groups with their own simple lens: encounter outcomes depend on relative density, technology, and biology (introgression as a gradual genetic trait pool rather than a "fusion" button; Green et al., 2010). Extinction of archaic groups emerges from small effective population (Allee effects), competition, climate and interbreeding. Not a scripted "replacement".
- **Technology as cultural ratchet:** complexity scales with effective population and connectivity; isolated groups can lose skills (Henrich, 2004; Kline & Boyd, 2010).
- **Demography**: minimum viable networks of several hundred people for mate exchange (Wobst, 1974); a band of c. 25–50 sits in a larger mating network.
- **Climate shocks** (abrupt Dansgaard–Oeschger events, Toba c. 74 ka whose effect on humans is debated) are drawn from reconstructed paleoclimate, with the debated effects reflected as probability distributions.
- **Disease**: low density limits epidemic spread; zoonoses and parasites matter locally.
- **No writing, no statistics**: the player sees only what the band can observe (their own camps, reports from guests at aggregation, oral memory with decay).

**Dominant archetypes and protocols.** Band egalitarianism; gift, silent trade, raid, intermarriage (see [InterRegimeExchange.md](./InterRegimeExchange.md)). "Other human" contact reuses the xeno-protocol framework in miniature (a deliberate rhyme with Era 8).

**Signature crises.** Famine in glacial advance; fission of the band; a dominator provoking leveling; a bottleneck; contested water.

**Soft transition.** E rising above c. 6,000 kcal/day from stored resources, sedentism and domestication (the Era 1 readiness profile) appear polity by polity wherever local plants, animals and climate allow (the historical bookmark reproduces first appearances in the Levant, the Yangtze/Yellow River basins, Mesoamerica, the Andes, the New Guinea highlands and the Sahel; in emergent mode the engine decides from physical inputs). The transition is also an **opt-in decision**: many foragers keep their regime for millennia.

**Counterfactual space.** Free: which bands thrive, intergroup alliances, whether Neanderthal admixture grows. Constrained: biology of interbreeding (limited fertility/viability effects), cultural ratchet. Fixed: climate forcing, sea level, geography. Plausible alternates: earlier/later Australia entry, a different Beringian timing; implausible: sapiens in the Americas by 130 ka (no evidence; rejected as out of the plausibility corridor unless Alternate World).

**What the player may know.** Locally observed ecology and group membership. No map beyond travelled ground (fog of knowledge). Era 0 ships a "What we do not know" panel explaining dating uncertainty.

**Languages.** All procedurally generated (§1.6a). The language engine's drift rate is calibrated to real language-change rates, not to any single language.

## 3. Era 1 — Neolithic and Early Complexity (10,000–3,000 BCE)

**Real situation.** After the Younger Dryas (12.9–11.7 ka), warm, stable Holocene climate. Independent agricultural origins: Fertile Crescent (wheat, barley, pulses, sheep, goat, cattle, pig), China (rice, millet), Mesoamerica (maize, squash), Andes (potato, quinoa, llama), New Guinea (taro, banana), Sahel and Ethiopia. Sedentary foragers precede farming (Natufian, c. 15–11.5 ka). Göbekli Tepe (c. 9500 BCE) shows monumental construction by non-farmers. Çatalhöyük (c. 7100–5700 BCE), Varna (c. 4500 BCE gold cemetery), Uruk (c. 4000–3100 BCE, writing c. 3300 BCE), Egypt (unification c. 3100 BCE), Caral (c. 3000 BCE). Sahara greened, then dried c. 5500 BP (deMenocal, 2000), pushing herders toward the Nile. Steppe pastoralism and the Yamnaya expansion begin (Haak et al., 2015).

**Bookmarks.**

| Date       | Setting                                             | Why interesting                                                             | Polities                                         |
| ---------- | --------------------------------------------------- | --------------------------------------------------------------------------- | ------------------------------------------------ |
| 10,000 BCE | Levant and Anatolia                                 | Foraging-to-farming threshold; sedentary hunters, ritual centres            | Natufian-like groups; Göbekli-like ritual centre |
| 7,000 BCE  | Fertile Crescent, plus Yangtze/Yellow River         | Farming spreads; Anatolian farmers expand west                              | Villages, farming bands, foraging bands          |
| 5,500 BCE  | Sahara margin, Danube, Mesopotamia                  | Climate drying; irrigation; first copper smelting                           | Pastoral bands, villages, proto-chiefdoms        |
| 3,500 BCE  | Uruk-Mesopotamia, Nile, Indus fringe, Pontic steppe | First cities; secondary products (plough, wool, wheel); steppe pastoralists | City-states, chiefdoms, steppe herders           |

**Player decisions.** Commit labour to fields or keep foraging; settle or stay mobile; storage and who controls it; irrigation and canals; kin-group alliances; first priests/ritual specialists; fortify; domesticate local species or import packages.

**Mechanics and constraints.**

- **Neolithic transition with health costs.** Farming raises fertility and total population (Bocquet-Appel, 2011) but typically lowers stature and worsens dental and skeletal health (Cohen & Armelagos, 1984; Larsen, 1995; Mummert et al., 2011), narrows diet, and brings crowding diseases and zoonoses (Wolfe, Dunavan & Diamond, 2007). Game effect: pop **health** and **mortality** are modelled separately from **population**: the polity may grow while individual wellbeing falls. Common indicators (stature, infant mortality) are shown to the Era Ledger, not hidden.
- **Storage → inequality.** Storable surplus allows storage control; inheritable wealth emerges (Bowles & Choi, 2013). Regime drift from egalitarian band to chiefdom is a function of storability, defensibility and population pressure, not a fixed technology.
- **Mobility option kept:** states that harm their subjects can lose them to mobile life; non-state spaces remain (Scott, 2009; Scott, 2017). "Grain states" are vulnerable to harvest failure and disease (Scott, 2017).
- **Irrigation and salinity** (Jacobsen & Adams, 1958): Mesopotamian yields decline with soil salinization; long-term constraints of the Fixed tier.
- **Climate events:** 8.2 ka cooling, African Humid Period end (c. 5.5 ka).
- **Crop packages follow latitude** (Diamond, 1997): crops spread east–west faster than north–south; a package outside its climate fails. Domesticable animals are few: of c. 148 large terrestrial herbivores, only 14 were domesticated (Diamond, 1997); the player cannot domesticate arbitrary species.
- **Tech as ratchet:** pottery, weaving, metallurgy (copper c. 5000 BCE), the plough, the wheel.

**Dominant archetypes and protocols.** Band (persists), chiefdom, early state; gift, tribute, silent trade, raid, port-of-trade precursors (obsidian networks). **Signature crises:** harvest failure; epidemic in a dense settlement; elite feasting overreach (Sahlins, 1972); steppe or mountain raiders; salinization.

**Soft transition to Era 2.** C passes a complexity threshold (administration of surplus, recorded accounts, urban fraction), I reaches writing/record-keeping, E approaches c. 12,000 kcal/day.

**Counterfactual space.** Free: which valleys centralize, whether chiefdoms stay egalitarian, steppe herders' routes. Constrained: crop/animal availability, diffusion rates. Fixed: Fertile Crescent plant geography, Sahara drying, river geography. Plausible: farming starts earlier or later in a region (within a few thousand years), writing arising elsewhere; implausible: horses domesticated in the Americas (no candidate species survived).

**Information.** Granary stock, village headcounts, memory; no census.

**Languages.** Procedural. Late bookmarks (3,500 BCE onward) may contain a **seeded Proto-Indo-European** steppe lineage and other seeds (§1.6b), flagged with confidence.

## 4. Era 2 — Antiquity (3000 BCE–500 CE)

**Real situation.** Bronze Age states: Egypt, Mesopotamia, Indus (Mature Harappan from c. 2600 BCE), Minoan/Mycenaean Aegean, Anatolia (Hatti), Shang/Zhou China. The Late Bronze Age "Amarna system" (14th c. BCE): the Great Kings of Egypt, Hatti, Babylon, Mitanni, Assyria addressed one another as "brothers" and exchanged gifts and brides (Cohen & Westbrook, 2000; Liverani, 1990). The **Bronze Age collapse** (c. 1200–1150 BCE): drought, earthquakes, migrations, systems failure and trade disruption destroyed palace economies (Cline, 2014; Drake, 2012; Tainter, 1988 for the general mechanism). Iron Age empires: Assyria, Achaemenid Persia, Han and Qin China, Maurya, Rome, Parthia, Kushan, Aksum. **Axial Age** (c. 800–200 BCE): Greek philosophy, Hebrew prophets, Upanishads and Buddha, Confucius and Laozi, Zoroaster (Jaspers, 1949), and the later finding that moralizing gods appear _after_ large-scale complexity (Whitehouse et al., 2019). Coinage (Lydia c. 600 BCE). Han census of 2 CE recorded c. 58 million; Rome at its height had some 50–60 million (Scheidel, 2017). The Antonine (165–180 CE) and Cyprian (249–262) plagues weakened Rome (Harper, 2017).

**Bookmarks.**

| Date     | Setting                                                          | Why interesting                                                             | Polities (sample)                                                              |
| -------- | ---------------------------------------------------------------- | --------------------------------------------------------------------------- | ------------------------------------------------------------------------------ |
| 2600 BCE | Egypt Old Kingdom, Early Dynastic Sumer, Indus                   | Pyramid-building labour mobilization; Indus without apparent kings          | Egypt, Sumerian city-states, Harappan cities, Caral                            |
| 1250 BCE | Eastern Mediterranean and Near East (Amarna aftermath)           | Great Kings' brotherhood and a fragile web of trade shortly before collapse | Egypt (Ramesses II), Hatti, Assyria, Babylon (Kassite), Mycenae, Ugarit, Shang |
| 750 BCE  | Assyrian apogee, Phoenician and Greek colonization, Zhou decline | Iron, alphabets, coinage soon; city-state vs empire                         | Assyria, Phoenician cities, Greek poleis, Etruscans, Zhou states, Nubia (Kush) |
| 323 BCE  | Alexander's death; Chandragupta; Warring States                  | Succession struggle of a mega-empire; Rome and Carthage rise                | Diadochi, Maurya, Qin and rivals, Rome, Carthage, steppe peoples               |
| 117 CE   | Peak of Rome; Parthia, Kushan, Han (Eastern Han), Aksum          | Four empires linked by the Silk and Indian Ocean routes; plagues ahead      | Rome, Parthia, Kushan, Han, Aksum, Xiongnu successors, Tamil kingdoms          |

**Player decisions (by archetype).** Tributary empire: census, tax and corvée, canals, roads, garrisons, succession, tribute from vassals. City-state republic: assembly votes, ostracism-like measures, colonies, grain imports. Nomadic confederation: grazing routes, raiding vs tribute-taking from sedentary neighbours (Turchin et al., 2013), khan succession. Temple economy: redistribution of grain and labour.

**Mechanics and constraints.**

- **Writing** enables accounts, laws and infrastructural power (Scott, 1998). Before writing, laws are customary; with it they can be enacted and enforced (LegalCode.md).
- **Bronze Age collapse as a systemic mechanic, not a scripted event.** Highly connected palace economies with specialized supply chains (tin, copper) are fragile; a combination of drought (Drake, 2012), raiders, and trade-link failure can cascade through the network. The engine tracks **supply-chain dependence** (tin routes) and **redistribution overload**; the 1200 BCE collapse is a calibration case for the cascade, and the player can arrest it by diversifying, stockpiling, switching to iron, or reducing palace dependence, but not for every polity (Cline, 2014). Emphasized: the collapse also gave rise to Phoenician/Philistine/Israelite polities and Iron Age decentralization.
- **Axial emergence:** religious innovation is a **culture-engine** output (prophetic movements, philosophical schools) conditioned on urbanization, literacy, war pressure and trade crossing (Whitehouse et al., 2019); the player can sponsor or suppress; the world will not "know" a given religion until it emerges.
- **Epidemics** (Antonine/Cyprian): trade connectivity raises disease import; pop and army mortality; manpower shocks. Recovery speed depends on social slack.
- **Secular cycles** (Turchin & Nefedov, 2009): population growth, elite overproduction, fiscal stress.
- **Money**: coinage (c. 600 BCE) changes the market solver; coin debasement as a fiscal tool with a legible cost.
- **Logistics:** army movement by river, sea and road; Roman road-network speed (c. 40–50 km/day for a march; messages about 50 km/day by relay, far faster by imperial post) limits control (van Creveld, 1977).

**Dominant archetypes and protocols.** Tributary empire, city-state republic, nomadic confederation, temple economy, early monarchy; port of trade (Kanesh, Ugarit, Naukratis), tribute and investiture, gift diplomacy (Amarna brotherhood), coin market, heqin marriage alliances, raid. **Signature crises:** palace-economy collapse; succession war; plague; barbarian invasion; debasement; peasant revolt.

**Soft transition to Era 3.** Loss or fragmentation of the late-antique state systems, spread of universal religions (Christianity, Buddhism, Islam), feudalization or administrative devolution; E ≈ c. 20,000–26,000 kcal/day in the core; I includes codex/paper and bureaucratic records. Triggered polity by polity; the Western Roman collapse (c. 476 CE) is an emergent possibility, not a scripted date.

**Counterfactual space.** Free: Rome's fate (survival of the Western empire is plausible but with strong strain: fiscal pressure, plague, steppe pressure), Alexander's survival, a unified Indian empire. Constrained: pre-modern logistics and agrarian ceilings (an ancient empire cannot industrialize without fuel and prime-mover discovery). Fixed: geography of rivers and steppe. Plausible: Carthaginian victory; implausible: ancient steam-industrial takeoff (mechanism and coal/iron are not co-located and scientific infrastructure is lacking).

**Information.** Census returns with known biases (late, partial, tax-motivated), reports by courier; tributary lens shows legible populations only (Scott, 1998).

**Languages.** Procedural languages continue, with **seeded real languages** by bookmark: Sumerian, Akkadian, Egyptian, Hittite, Mycenaean Greek (Linear B), Old Chinese, Sanskrit/Vedic, Latin, etc., each with a decipherment/attestation grade. Language isolates keep unknown relationships.

## 5. Era 3 — Post-Classical (500–1450)

**Real situation.** Post-Roman West fragmented; Byzantine Empire; the Islamic caliphates (Umayyad, Abbasid) united a zone from Iberia to the Indus; Tang then Song China (Song paper money, iron and coal industry, Hartwell, 1962; Elvin, 1973); Carolingians and feudal Europe (Bloch, 1939–40); Mongol Empire (1206 onward) that linked Eurasia and carried plague; West African Ghana–Mali–Songhai gold; Mesoamerican and Andean states; Polynesian long-range settlement of East Polynesia c. 1190–1290 CE (Wilmshurst et al., 2011). Climate: Medieval Climate Anomaly, then the Little Ice Age and the Great Famine of 1315–17 (Jordan, 1996). **Justinianic Plague** (541–549 CE) and the **Black Death** (1346–1353) killed perhaps a third to over half of Europe and large shares elsewhere (Benedictow, 2004; Alfani & Murphy, 2017); _Yersinia pestis_ ancient DNA confirms the pathogen (Bos et al., 2011). Trade institutions: bills of exchange, commenda contracts, the Maghribi coalition (Greif, 1993).

**Bookmarks.**

| Date | Setting                                  | Why interesting                                                                              | Polities (sample)                                                            |
| ---- | ---------------------------------------- | -------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------- |
| 541  | Eastern Roman, Sasanian, post-Roman West | Plague arrives; reconquest overreach; climate shock (536 volcanic veil)                      | Byzantium, Sasanians, Franks, Visigoths, Avars, Turks, Aksum                 |
| 750  | Abbasid revolution; Tang; Carolingian    | Cultural and religious integration; An Lushan rebellion                                      | Abbasids, Tang, Umayyads of Córdoba, Franks, Tibet, Srivijaya, Rashtrakutas  |
| 1000 | Multipolar Eurasia and Africa            | Song commerce, Chola maritime, Fatimid, Ghana, Cahokia, Norse reach America                  | Song, Liao, Cholas, Fatimids, Ghana, HRE, Kiev, Angkor, Tiwanaku/Wari legacy |
| 1206 | Eve of Chinggis Khan's rise              | Steppe unification; the Mongol shock on all settled states                                   | Mongols, Jin, Xia, Song, Khwarezm, Abbasid rump, Georgia, Delhi Sultanate    |
| 1340 | Just before the Black Death              | Peak of pre-plague trade; a Malthusian squeeze; decisions about quarantine and wage controls | Yuan collapse, Mamluks, Mali, Venice/Genoa, England, France, Ottomans-to-be  |

**Player decisions.** Feudal: grant fiefs, call levies (needs vassal consent), marriage alliances, Church relations, castle vs frontier; theocracy: doctrine and heresy; nomadic empire: succession and tribute demands; Italian republics: loans, galleys, bills of exchange; Song bureaucracy: examinations, paper money issue, grain granaries.

**Mechanics and constraints.**

- **Pandemic mechanic.** Plague spreads along trade routes, ports and armies; transmission depends on connectivity, urban density and sanitation knowledge (miasma vs contagion beliefs shape responses: quarantine invented in Ragusa, 1377, adoption varies by regime). **Mortality 30–60 % of exposed regions**, with large regional variation; the polity's response options (flight, quarantine, ritual, wage controls) are limited by what contemporaries believed. After the plague, labour scarcity raises wages and weakens servile ties in some regions but triggers coercion in others (the "second serfdom" divergence; see Economy.md).
- **Feudal consent mechanic:** levies and taxes require vassal assent; centralization has a cost (Bloch, 1939–40; Magna Carta-like constraints emerge from the legal engine).
- **Mongol phase:** steppe military mobility; the Pax Mongolica lowers friction for caravans and for pathogens.
- **Indian Ocean monsoon system** schedules sea trade: ships sail with the seasonal winds (hard seasonal windows even at monthly ticks).
- **Credit institutions:** bills of exchange and trade diasporas as protocol gateways (Greif, 1993; Curtin, 1984).
- **Climate:** Medieval Warm → Little Ice Age; crop zones shift; the 1315–17 famine.
- **Information:** letters, monks, merchants; reports are weeks to months old; map knowledge uncertain (portolans, Ptolemaic and local maps).

**Dominant archetypes and protocols.** Feudal polity, theocracy, nomadic empire, city-state republic, tributary empire (Song/Yuan/Ming), caliphal states; bills of exchange, trade diasporas, tribute and investiture, port of trade (Canton, Malacca, Kilwa), gift, raid. **Signature crises:** plague; Mongol invasion; schism and heresy; succession fragmentation; a Malthusian squeeze (Turchin & Nefedov, 2009); peasant revolt (1381); famine.

**Soft transition to Era 4.** Oceanic navigation and gunpowder at scale, printing, chartered finance, and global connectivity push the E and C components up. In the historical bookmarks this occurs first in Atlantic Europe, the Ottoman, Mughal and Ming/Qing zones; in emergent mode, whichever polities meet the physical and institutional conditions cross first (see [GeographyAndDivergence.md](./GeographyAndDivergence.md)). Others follow by contact.

**Counterfactual space.** Free: Mongol success vs failure at Ain Jalut (1260), a different Black Death regional pattern, Song survival, an earlier Chinese oceanic empire (Zheng He voyages 1405–1433 continued). Constrained: monsoon and wind systems; disease ecology. Fixed: plague reservoirs in Central Asia. Plausible: Chinese presence in East Africa; implausible: Western Europe skipping plague entirely (the vector is fixed and trade-linked, but mortality is variable).

**Languages.** Many seeded languages here have written attestation and are **richly constrained**: Arabic, Middle Chinese, Old Norse, Old English, Old Church Slavonic and **Proto-Slavic** (the common Slavic stage c. 500–1000 CE with its expansion), Old Turkic, Sanskrit–Prakrit, Old Javanese, Nahuatl/Quechua (later). The Slavic expansion is a calibration case for lineage-carried vocabulary and a natural Transplant example (§1.6c).

## 6. Era 4 — Early Modern (1450–1800)

**Real situation.** The Columbian exchange (Crosby, 1972; Nunn & Qian, 2010): maize, potato, cassava, tobacco, sugar plantations; Old World diseases killed an estimated 50–90 % of Native American populations in a century (Koch et al., 2019 estimate c. 56 million deaths and a CO₂ dip in the 1610 ice-core record). Silver from Potosí and Mexico flowed to China via Manila (Flynn & Giráldez, 1995). The Atlantic slave trade moved c. 12.5 million people, c. 10.7 million arriving (Eltis & Richardson, 2010). Ottoman, Safavid, Mughal, Ming→Qing (1644), Tokugawa (1603), Russia expanding east, Habsburg and Bourbon rivalries; the "Military Revolution" and fiscal-military state (Parker, 1988; Tilly, 1990); printing and the scientific revolution (Dittmar, 2011). The "General Crisis" of the 17th century (Parker, 2013) tied to the Little Ice Age. Great Divergence debates: coal and colonial "ghost acres" (Pomeranz, 2000), high wages and cheap energy in Britain (Allen, 2009). Joint-stock chartered companies: East India Company (1600), VOC (1602); financial bubbles (Dutch tulip mania, 1637; South Sea, 1720; Minsky, 1986).

**Bookmarks.**

| Date | Setting                                         | Why interesting                                                             | Polities (sample)                                                                      |
| ---- | ----------------------------------------------- | --------------------------------------------------------------------------- | -------------------------------------------------------------------------------------- |
| 1453 | Fall of Constantinople; gunpowder era dawn      | Gunpowder siege; Ottoman rise; Iberian maritime ventures begin              | Ottomans, Byzantium (last), Venice, Portugal, Castile, Ming, Timurids, Mamluks         |
| 1492 | Eve of contact: Atlantic and Americas           | Americas before epidemic; Granada falls; Columbus's voyage as a possibility | Castile/Aragon, Portugal, Aztec Triple Alliance, Inca, Mississippian remnants, Songhai |
| 1600 | Global joint-stock era; Ming decline; Tokugawa  | Silver, companies, Little Ice Age crisis                                    | Ming, Japan, Mughals, Safavids, England, Dutch Republic, Spain, Russia, Ottomans       |
| 1648 | Peace of Westphalia; Qing consolidation         | Fiscal-military state formation; the General Crisis settles                 | France, Habsburgs, Sweden, Dutch, Qing, Mughals, Ottomans                              |
| 1750 | Pre-industrial peak; British fiscal-naval state | Qianlong's China, Plassey (1757) ahead, Enlightenment, Seven Years' War     | Britain, France, Qing, Mughal successor states, Russia, Prussia, Ottomans, Tokugawa    |

**Player decisions.** Chartered company vs state fleet; bullion policy; colonial charters (extraction institutions vs settlement; Acemoglu, Johnson & Robinson, 2005); wars and subsidies; religious toleration; tax farming; whether to open or close ports (Canton system from 1757, Tokugawa limited trade); response to epidemic and famine; science patronage. Atrocity systems (the slave trade, conquest violence) are shown through **consequences and costs** to the societies involved, never as an optimal build.

**Mechanics and constraints.**

- **Columbian exchange as a contact mechanic.** When two disease pools meet, the **immunologically naive** population suffers mortality shocks that depend on pathogen repertoire, density and health; regimes and states collapse as consequences (labour loss, legitimacy loss, succession chaos), not by decree. Food crops (potato, maize) raise carrying capacity in the Old World (Nunn & Qian, 2011).
- **Ocean-navigation logistics:** wind systems (trade winds, Roaring Forties, monsoon), the volta do mar, scurvy, ship classes; transatlantic letters take 1–3 months, Asia 1–2 years (the Council of the Indies' "I obey but do not comply" practice shows how delay shapes control; the same pattern re-appears in the space era).
- **Fiscal-military state:** war finance via debt markets (the English model) vs tax farming vs bullion; credibility as a state variable.
- **Mercantile absolutism** vs **city republic**; monopoly and smuggling.
- **Print and information:** pamphlets, newspapers; public-opinion pressure appears with printing and literacy.
- **Population:** recovery and growth; climate; epidemic return of plague, smallpox, typhus.
- **Colonial extraction and its legacies** (Acemoglu, Johnson & Robinson, 2001 — colonial origins; reversal of fortune) arise from the engine rather than being scripted.

**Dominant archetypes and protocols.** Mercantile absolutism, city republic, tributary empires (Qing, Mughal, Ottoman), feudal remnants, colonial polities; chartered company, colonial extraction, port of trade (Canton, Dejima), tribute (Qing), market (Amsterdam), smuggling, unequal arrangements; the first globally integrated silver market. **Signature crises:** sovereign debt default; bubble; religious war; succession war; peasant revolt; plantation uprising; epidemic in a naive population.

**Soft transition to Era 5.** Coal-fuelled mechanization plus patent and capital institutions, railways and telegraph, and mass literacy. The historical bookmark reproduces the British (then Belgian) lead and diffusion with country-specific lags (Gerschenkron, 1962); in emergent mode the lead goes to whichever polity combines cheap accessible energy, high wages relative to energy cost, and institutions that reward innovation (Allen, 2009), and may be elsewhere or absent.

**Counterfactual space.** Free: who reaches the Americas first, Aztec–Spanish alliances, Dutch vs English dominance, Mughal consolidation, Japanese or Chinese overseas expansion. Constrained: Atlantic wind systems; contact is probable once ships can cross (Polynesian–Native American contact c. 1200 CE; Ioannidis et al., 2020), so "no contact" is not an available setting. Fixed: disease pools; the mortality shock cannot be wished away (but its size varies with starting health and social response). Plausible: a stronger Inca/Aztec response; implausible: an American polity matching European gunpowder armies without Old World contact in that time.

**Languages.** Seeded: Early Modern English, French, Spanish, Portuguese, Dutch, Ottoman Turkish, Persian, Classical Chinese/Manchu, Japanese, Nahuatl, Quechua, plus pidgin and creole formation as emergent contact languages (the engine allows contact languages to arise in trade enclaves).

## 7. Era 5 — Industrial (1800–1945)

**Real situation.** Industrial Revolution in Britain, then Europe, the United States, Japan after the Meiji Restoration (1868); the gold standard (Eichengreen, 1992); railways, steamships, the telegraph (transatlantic cable 1866) that collapse information delay; the "imperialism of free trade" (Robinson & Gallagher, 1953), unequal treaties (Nanking 1842; Perry 1853–54); the Taiping War (1850–64) with tens of millions dead; the Irish and Indian famines (Davis, 2001); Russian emancipation (1861); German and Italian unification; Spanish flu (c. 50 million; Johnson & Mueller, 2002); World War I (1914–18; roughly 10 million military deaths); Russian Revolution and the Soviet planned economy (First Five-Year Plan from 1928; Allen, 2003); Weimar hyperinflation (Cagan, 1956); the Great Depression and gold-standard collapse (Eichengreen & Sachs, 1985); World War II (1939–45; roughly 70–85 million deaths including civilians) and total mobilization (Harrison, 1998). Statistical state: censuses and national accounts appear and shape what rulers can see (Scott, 1998).

**Bookmarks.**

| Date | Setting                                                | Why interesting                                                               | Polities (sample)                                                                        |
| ---- | ------------------------------------------------------ | ----------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------- |
| 1815 | After Waterloo; Congress of Vienna                     | Concert of Europe; early industrial Britain; Latin American independence wars | Britain, France, Russia, Austria, Prussia, Ottomans, Qing, Tokugawa, US, Mughal remnants |
| 1840 | Eve of the Opium War (**S1 vertical slice start**)     | Unequal treaty creation; Europe–Russia–East Asia contrast of lenses           | Britain, France, Russia, Qing, Tokugawa, Ottomans, Prussia/German states, US             |
| 1870 | Meiji Japan, Franco-Prussian War, gold standard spread | Catch-up industrialization; telegraph/rail; imperial scramble                 | Germany, France, Britain, Japan, US, Russia, Ottomans, Qing                              |
| 1914 | July Crisis                                            | Alliance system and mobilization timetables (Schlieffen constraints)          | Great powers, Ottomans, Serbia, Japan, US                                                |
| 1929 | Eve of the Great Depression and first Five-Year Plan   | Capitalism, planning and fascist corporatism diverge                          | USA, USSR, UK, Germany, Japan, France, Italy, Republic of China                          |
| 1939 | Eve of World War II                                    | Rearmament; clearing agreements; the end of the gold standard                 | Major powers and colonial empires                                                        |

**Player decisions.** Liberal capitalism: central bank (maybe not controlled), tariffs, franchise, labour law, empire; central planning: plan targets, collectivization, purges (shown with human consequence); Meiji-type developmental states: guided credit, conscription, patent import; war: mobilization timing, alliances, rail timetables; finance: gold-standard adherence.

**Mechanics and constraints.**

- **Statistics become available** (censuses, trade statistics, national accounts) **in a regime-dependent way**: the liberal lens gets noisy-but-honest price series; the planning lens gets reports distorted by incentives (Weitzman, 1980; Kornai, 1980); the player never sees "true" GDP.
- **Time compression:** telegraph and railway shrink command delay: a colonial order that took six months now takes hours (1866 cable) — game ticks get finer (week → day).
- **Financial instability** (Kindleberger, 1978; Minsky, 1986) and gold-standard transmission of shocks; protocols: clearing and bilateral barter (1934 onward) when hard currency fails.
- **Industrial war:** logistics by rail, attrition; Lanchester-type exchange rates with trenches and machine guns; mobilization timetables as constraints; total war economies (Harrison, 1998).
- **Demographic transition begins** (Galor & Weil, 2000; Lee, 2003); urbanization and public-health transitions; pandemic: 1918 influenza.
- **Ideological regime transitions** (revolution and coup) use the dual-power mechanics of RegimeSystem.md §7.
- **Imperial economy:** colonial extraction vs development; asymmetry of exchange protocols; legitimacy costs.

**Dominant archetypes and protocols.** Liberal market capitalism, mercantile remnants, central planning (after c. 1928), developmental states (Meiji Japan), corporatist authoritarianism, colonial polities, theocratic remnants; unequal treaty, clearing, smuggling, concessions, chartered-company remnants, market (gold standard). **Signature crises:** financial panic; revolution; hyperinflation; mobilization trap; famine (collectivization or imperial extraction); epidemic.

**Soft transition to Era 6.** Nuclear weapons, electronics and computing, global institutions (UN, Bretton Woods), decolonization, television; E > c. 70,000 kcal/day in industrial cores; I includes statistical-state plus early computing.

**Counterfactual space.** Free: no World War I, a different Russian Revolution outcome, Qing reform, German victory in 1914. Constrained: coal/iron endowment and rail needs; demographic transition timing. Fixed: resource geology (Ruhr, Donbas, Pennsylvania). Plausible: Chinese industrialization earlier with different politics (S1 test); implausible: an industrial Africa without capital goods and institutions by 1870.

**Languages.** Seeded modern languages with attested standardization processes; nationalism-driven standardization (language policy as a law clause, see [CultureAndReligion.md](./CultureAndReligion.md)); emergent pidgins, new loanwords.

## 8. Era 6 — Modern and Information (1945–2050)

**Real situation.** The postwar order: UN, Bretton Woods (1944), GATT; decolonization (India 1947, Indonesia 1949, Africa 1950s–60s); the Cold War (Gaddis, 2005; Westad, 2005): NATO and Warsaw Pact, COMECON; the PRC (1949); Bandung (1955); the Cuban crisis (1962); the Nixon shock (1971); Deng's reforms and the Shenzhen SEZ (1980); Volcker; the collapse of the USSR (1991) and divergent transitions (Poland vs Russia; Kornai, 1992); China's WTO entry (2001); the 2008 financial crisis; COVID-19 (2020); containerization (Levinson, 2006; Bernhofen et al., 2016); the Green Revolution (Evenson & Gollin, 2003); fertility transitions (Lee, 2003); information technology and platform economies (Castells, 1996). Nuclear deterrence (Schelling, 1960); near-miss history (Sagan, 1993). Climate change enters policy (IPCC reports; UNFCCC 1992; Paris 2015).

**Bookmarks.**

| Date | Setting                             | Why interesting                                                         | Polities (sample)                                                       |
| ---- | ----------------------------------- | ----------------------------------------------------------------------- | ----------------------------------------------------------------------- |
| 1945 | Postwar ruins; UN and Bretton Woods | Bloc formation; decolonization pressure; atomic monopoly ending         | US, USSR, UK, France, China (ROC/CCP), India, Japan (occupied), Germany |
| 1962 | Cuban crisis                        | Nuclear brinkmanship with hotline-less communication delays             | US, USSR, Cuba, China, NATO, non-aligned                                |
| 1978 | Eve of reform era                   | Stagflation vs Deng; Shenzhen planned; Volcker; Iran                    | China, US, USSR, Japan, Iran, Gulf states, India, Brazil                |
| 1989 | Fall of the Soviet bloc             | Shock therapy vs gradualism; the end of COMECON clearing                | USSR, Poland, Hungary, East Germany, China, US, EU-to-be                |
| 2008 | Global financial crisis             | Interdependence and sovereign-debt; multipolar rise                     | US, EU, China, Russia, India, Gulf states, Brazil                       |
| 2026 | The present (**open-future start**) | Climate, demography, AI, geopolitical fragmentation; real data to ~2025 | All current states, sensitive-content handling required (see §10)       |

**Player decisions.** CME/LME: tripartite bargaining or central-bank independence; developmental state: credit guidance and export discipline; market socialism: enterprise councils; central planning to its end: plan reform vs liberalization; SEZs and joint ventures; aid and conditionality; nuclear posture; alliance entry; climate and energy transition; digital regulation; migration.

**Mechanics and constraints.**

- **Nuclear risk** is modelled as a hazard with realistic, uncertain base rates and **escalation ladders**, not a "win button"; a full-scale US–Russia exchange would cause global famine from soot (Xia et al., 2022 estimate billions at risk). The player can reduce or raise hazard but never remove it.
- **Bloc economics:** COMECON transferable ruble, bilateral clearing, multilateral clearing unions, Bretton Woods fixed-rate regime; protocol effects and contamination (see [InterRegimeExchange.md](./InterRegimeExchange.md)).
- **Decolonization:** polities exit empires through negotiated or violent paths; successor states inherit borders and legal codes; economic dependency persists through the protocol layer.
- **Demographic and fertility transitions:** national data from the UN, with player policy affecting only a part.
- **Energy and climate**: fossil dependence; renewables learning curves; carbon budgets (§10).
- **Information era:** statistical agencies, satellites; planning regimes gain computation capacity (Medina, 2011; Cockshott & Cottrell, 1993 as historical-economic arguments, not predictions).
- **Pandemic and supply chains:** just-in-time fragility shown by COVID-19.
- **Sensitive history:** recent events involve living memory; atrocity systems are consequences, not mechanics; real leaders' names are used only as historical records, and scenario text avoids defamation (Content policy in [Overview.md](./Overview.md) §10).

**Dominant archetypes and protocols.** CME/social democracy, LME, developmental state, central planning, market socialism, corporatist authoritarianism, theocracy, post-colonial hybrids; multilateral clearing, SEZ, aid, JV, unequal-treaty remnants (sanctions as a negative protocol), market. **Signature crises:** balance-of-payments crisis; debt crisis; nuclear confrontation; coup; stagflation; ageing and fiscal strain; supply-chain shock; financial crash; pandemic.

**Soft transition to Era 7.** Not tied to a date: **sustained, commercially or state-funded access to space** (launch cost per kg and in-space resource use) and **automation** pass thresholds (see SpaceAndXenology.md §2). A polity reaching Era 7 conditions earlier than 2050 is plausible; one never reaching them is also plausible.

**Counterfactual space.** Free: Cold War outcomes, the Chinese reform path, European integration, climate policy, AI governance. Constrained: demography (people already born), energy infrastructure lifetimes, nuclear stockpiles. Fixed: physics of climate and resources. Plausible: a Soviet reform survival; implausible: instant decarbonisation.

**Languages.** Languages and their standardization are real; no player-driven new-language engineering unless via language policy. Code-switching and borrowing emerge.

## 9. Era 7 and Era 8 — Solar and Interstellar (2050–)

These eras are summarized here and specified in [SpaceAndXenology.md](./SpaceAndXenology.md).

| Aspect                  | Era 7 — Solar (2050–2300)                                                                                         | Era 8 — Interstellar (2300–)                                                                          |
| ----------------------- | ----------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------- |
| Situation               | Launch costs collapse (or do not); lunar and asteroid industry; Mars outposts; orbital habitats                   | Robotic or crewed probes; light-lag measured in years; real nearby stars; contact possible            |
| Bookmarks               | 2050 Earth-bound world with orbital industry; 2100 Moon bases; 2200 Mars towns and belt mining; 2300 outer system | 2300 first probes; 2400 first colonies; 2500+ colonies drift; alien bookmarks generated by the engine |
| Decisions               | Charters, launch investment, space law, resource claims, defence of orbit                                         | Generation ship vs probe, colony targets, protocols for contact, trade of information                 |
| Mechanics               | Delta-v, transfer windows, light-lag charters, resource regimes                                                   | Relativistic cost, in-transit interest, xeno-protocols, Drake-parameter scenarios                     |
| Archetypes              | + corporate sovereignty, cybernetic planning, post-scarcity commons, algorithmic technocracy                      | + alien regimes with hidden axes; drifted colonial regimes                                            |
| Tick                    | 1 day (delay-aware)                                                                                               | 1 month (delay-aware)                                                                                 |
| Soft transition trigger | Cheap launch, in-space industry, closed-loop life support                                                         | A polity running a colony outside the home-system light-lag horizon (>1 light-day charter)            |
| Counterfactual space    | Free: law, institutions; Constrained: delta-v and energy; Fixed: orbital mechanics, light speed                   | Free: alliances, contact policy; Constrained: biology and distance; Fixed: stars and light speed      |
| Uncertainty             | Everything after 2026 is an extrapolation shown with cones (§10)                                                  | Purely speculative; labelled **Speculative** on every card                                            |

## 10. The Open Future (2025 Onward)

The game treats history up to the data horizon (c. 2025) as record, and everything later as **extrapolation with honest uncertainty**. The present is not special: it is the first bookmark of the open future.

### 10.1 Principles

1. **Reference trajectories, not predictions.** The default continuation is seeded from published scenario families, not from the designers' opinion, and labelled **"Reference trajectory (not a forecast)"**.
2. **Show cones, not lines.** Every forward quantity is displayed as a median with a range (a "fan"), widening with time. Real-world forecasting skill decays quickly beyond a few years (Tetlock, 2005; Tetlock & Gardner, 2015), so the UI never shows a single future value.
3. **Stochastic shocks use base rates.** Pandemics, nuclear incidents, large volcanic eruptions and financial crises are drawn from historical frequencies (e.g., COVID-scale pandemics at roughly 2 % per year, Marani et al., 2021), with the base-rate source in the tooltip.
4. **Player choices matter; the baseline moves.** The scenario fans are conditioned on in-game policy (carbon price, migration, technology funding), so the game is a counterfactual lab, not a script.
5. **No ideological endpoint.** Futures include degrowth, growth, fragmentation, techno-optimistic and stagnation paths; regimes compete on fitness (P6).

### 10.2 Sources per domain

| Domain      | Reference data (as of the writing of this doc)                                                                                                                                                                                                                                                       | Uncertainty representation                                                                                                                                           |
| ----------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Demography  | UN World Population Prospects 2024 median: world population peaks near 10.3 billion in the 2080s, global fertility c. 2.2 in 2024; Vollset et al. (2020, Lancet) projected a lower peak (c. 9.7 billion c. 2064)                                                                                     | Two methodological families shown; fertility trajectories are the largest uncertainty; the game samples both                                                         |
| Climate     | Observed warming c. 1.2–1.3 °C above pre-industrial in the 2015–2024 mean, with 2024 as the first single year above 1.5 °C; IPCC AR6 scenario families (SSPs; O'Neill et al., 2014); equilibrium sensitivity likely 2.5–4 °C (best estimate 3 °C); sea level to 2100 0.3–1.0 m depending on scenario | Climate sensitivity sampled from the AR6 likely range; tipping elements with probabilities (Armstrong McKay et al., 2022)                                            |
| Energy      | Primary energy c. 600+ EJ/year (c. 20 TW); fossil fuels c. 80 %; cheap solar and batteries are on steep learning curves                                                                                                                                                                              | Technology-cost learning curves with ranges; scenario families rather than point forecasts                                                                           |
| Economy     | Convergence/divergence, debt levels, trade fragmentation                                                                                                                                                                                                                                             | Scenario families; regime-dependent                                                                                                                                  |
| Technology  | AI capability, automation, biotech                                                                                                                                                                                                                                                                   | Wide cones; the game exposes **technology fields** with uncertain rates rather than predicted dates (Acemoglu & Restrepo, 2018 for labour effects as one hypothesis) |
| Geopolitics | Current alliance structure                                                                                                                                                                                                                                                                           | Hazard model: no predetermined winner                                                                                                                                |

_(Numbers must be refreshed against the latest releases at implementation time; the engine stores the source and vintage with every reference series.)_

### 10.3 Technique

- **Ensembles:** each new game samples a trajectory from the scenario ensemble; the player sees a "fan" of possible futures for key variables, and the actually sampled trajectory reveals itself only as time passes.
- **Climate module:** a simple energy-balance model (forcing from CO₂ emissions; ocean heat uptake) calibrated to the AR6 range; sea-level rise **changes the map** (coastlines in the high-resolution era), as in Era 0 but reversed.
- **Demography:** cohort-component model with fertility determined by education, income, urbanization, norms and policy (Galor & Weil, 2000; Lee, 2003).
- **Calibration:** back-testing the same machinery on 1950–2025 (e.g., forecast 1975–2025 from 1975 data) to document its error bars to players: "In back-tests from 1980, our 30-year population cones contained the realised value X % of the time."
- **Sensitive current politics:** extrapolations of named current leaders or ongoing wars are avoided: the 2026 bookmark freezes state of record and lets the engine generate succession and policy changes from structural models, not predictions about individuals.

### 10.4 Era 7 is not a prophecy

Era 7's date (2050–2300) is a window, not a claim. The Solar-era decision is "if the launch-cost and automation thresholds are crossed" — if the sampled trajectory does not cross them, the world stays in Era 6 for more ticks, and the game says so.

## 11. Counterfactual Summary Matrix

| Era | Free (what can plausibly differ)                              | Constrained                                          | Fixed                                          |
| --- | ------------------------------------------------------------- | ---------------------------------------------------- | ---------------------------------------------- |
| 0   | Which bands thrive; extent of archaic admixture; route timing | Cultural ratchet; interbreeding biology              | Climate curve; sea level; geography            |
| 1   | Which valleys centralize; chiefdom paths; pastoralist routes  | Crop/animal availability; latitude                   | Domesticable species; Sahara drying            |
| 2   | Empires' survival; religions; successions                     | Agrarian logistic ceilings; epidemic exposure        | River and steppe geography                     |
| 3   | Mongol outcomes; Song survival; plague regional pattern       | Monsoon and wind systems; disease ecology            | Plague reservoirs; resource geology            |
| 4   | Contact order; colonial regimes; company vs state             | Atlantic contact probability; naive-population shock | Disease pools; wind systems                    |
| 5   | World War timing; revolution outcomes; reform paths           | Coal/iron endowment; demographic transition timing   | Resource geology                               |
| 6   | Cold War path; reform; climate policy; AI governance          | Demography; infrastructure lifetimes                 | Climate physics; resource limits               |
| 7–8 | Law, charters, contact policy                                 | Delta-v, energy, biology                             | Orbital mechanics; light speed; star positions |

## 12. Realism vs. Abstraction

| Abstraction                                                         | Why                                                          | What is kept real                                                        |
| ------------------------------------------------------------------- | ------------------------------------------------------------ | ------------------------------------------------------------------------ |
| Era readiness (E, I, C) as a derived index                          | Needed to schedule tick lengths and available verbs          | Built from measurable quantities (kcal, records tech, Seshat complexity) |
| Reconstructed bookmark states with ranges                           | Prehistoric and ancient data are incomplete                  | Ranges shown; fidelity grades                                            |
| Plague, collapse and contact as emergent cascades with tuned params | Real mechanisms are multicausal and parameters are uncertain | Mechanisms from literature; Why-trace                                    |
| Procedural languages before real seeds                              | Comparative method cannot reach beyond c. 6,000–10,000 years | Honest labelling; real drift rates                                       |
| Transplant mode                                                     | Owner's counterfactual requirement                           | Labelled counterfactual; Fixed-tier enforcement                          |
| Open future by ensembles                                            | Forecasts of the 21st century are uncertain                  | Cones, sources and vintages                                              |
| Session lengths and bookmark selection                              | Playability                                                  | Bookmarks are real dates with real polities                              |

## 13. Proposed Changes to Existing Docs

- [EraProgression.md](./EraProgression.md): add a pointer to §1.2 (Era Readiness) as the definition of "soft boundaries", and the fine-window concept in §1.3.
- [Overview.md](./Overview.md) §5: state that languages before the first real seed are procedural; reference [LanguageAndHeritage.md](./LanguageAndHeritage.md).
- [EraProgression.md](./EraProgression.md) §1 table: Era 6 span "1945–2050" should be marked "after c. 2026: reference trajectory (extrapolation)".

## 14. Open Questions

- How far back can real language seeds go before they become misleading (Proto-Indo-European is debated in its homeland; Proto-Sino-Tibetan and Proto-Niger-Congo are less settled)? Proposal: seed only where a consensus-grade reconstruction exists, otherwise leave procedural.
- Should the 2026 bookmark include real named incumbents? Proposal: yes as roles, with care for defamation; leave names editable.
- How to calibrate the plague and collapse cascades: held-out tests against Seshat and plague mortality datasets (planned in [EvaluationPlan.md](./EvaluationPlan.md)).
