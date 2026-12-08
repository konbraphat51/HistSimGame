# Language and Heritage — Generative Culture

> Design draft v0.2 (2026-12-08). Japanese version: [LanguageAndHeritage.ja.md](./LanguageAndHeritage.ja.md). Overview: [Overview.md](./Overview.md)

This document owns the **generative** side of culture: how languages, words, dishes, garments, houses, kinship forms, rituals, music, calendars and other concrete cultural artifacts come into being, change, travel and get their names. Identity, religion as an institution, ideology, legitimacy and propaganda belong to [CultureAndReligion.md](./CultureAndReligion.md). Why some regions get ahead belongs to [GeographyAndDivergence.md](./GeographyAndDivergence.md).

## 1. Target Experience

The campaign starts with the emergence of _Homo sapiens_. If history runs differently, culture must come out differently **all the way down**. The owner's benchmark:

> If Slavic speakers had been the indigenous people of the Americas, the taco would not exist as a "Mexican dish with a Russian name". A different dish would exist, shaped by American crops, by the cooking techniques that lineage carried, and **named by words descending from Slavic roots**.

Three properties follow, and they are the acceptance tests for every system in this document:

| Test                 | Meaning                                                                                                                                                                      |
| -------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Derivability**     | Every artifact and every name has an ancestry that can be traced back, step by step, to inputs (environment, inherited practice, contact, word formation, sound change)      |
| **Locality**         | The environment sets what is possible (ingredients, materials, climate); the cultural lineage selects among the possibilities and gives the form                             |
| **Non-essentialism** | A lineage carries practices and words, never innate dispositions. Nothing is "Slavic" by nature; a Slavic-derived dish exists only because a practice and a lexicon traveled |

## 2. Design Principles

| #   | Principle                                    | Consequence                                                                                                                                                                                                                          |
| --- | -------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| G1  | **Copy with modification**                   | Culture is modeled as transmission + variation + selection (Boyd & Richerson, 1985; Mesoudi, 2011). Every artifact is a modified copy of an earlier one or a recombination of borrowed parts; nothing is drawn from a "culture pack" |
| G2  | **Environment proposes, lineage disposes**   | Biogeography and technology define the option set; inherited practice, prestige and chance choose within it                                                                                                                          |
| G3  | **Names are derived, never picked**          | Every name is produced by the language engine from a lexicon by word-formation rules, so its etymology is recoverable                                                                                                                |
| G4  | **Deep time means emergence**                | In a campaign from 300,000 BP, no real language family, religion or cuisine exists; they are generated. Real cultures enter only through historical bookmarks (§8)                                                                   |
| G5  | **Structured, not free text**                | Artifacts are points in structured feature spaces modeled on cross-cultural databases (Ethnographic Atlas, D-PLACE; Murdock, 1967; Kirby et al., 2016), so gameplay systems can read them. Prose is decoration on top                |
| G6  | **Function, not identity, drives mechanics** | A dish affects nutrition and famine resilience; a house form affects fire and earthquake losses. There is never a "+5% for culture X"                                                                                                |
| G7  | **Everything explains itself**               | Each artifact has a Codex page with its ancestry and etymology ("why?" trace), satisfying Plausibility ([Overview.md](./Overview.md) §1.1)                                                                                           |

## 3. System Overview

```mermaid
flowchart TB
  ENV["Environment layers<br/>(climate, biome, wild species, minerals)"] --> DOM["Domestication and resource set<br/>(§6)"]
  TECH["Technology<br/>(Technology.md)"] --> OPT
  DOM --> OPT["Option set O(region, t)<br/>ingredients, materials, techniques"]
  TRADE["Exchange channels<br/>(InterRegimeExchange.md)"] --> OPT
  OPT --> PRAC["Practice lineages per domain<br/>(copy-mutate, §5)"]
  LANG["Language engine<br/>(lexicon, sound change, borrowing, §4)"] --> NAME["Naming<br/>(word formation)"]
  PRAC --> ART["Artifacts<br/>(dish, garment, house, rite, ...)"]
  NAME --> ART
  ART --> FX["Gameplay effects<br/>(nutrition, defense, cohesion, trade goods)"]
  ART --> CODEX["Heritage Codex<br/>(ancestry + etymology)"]
  TRADE --> LANG
```

### 3.1 Core data model

| Entity           | Fields (sketch)                                                                                          | Notes                                                                                                          |
| ---------------- | -------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------- |
| `Lineage`        | id, parent, split date, regions, speaker population                                                      | A cultural lineage = a population that shares transmission history; can split and merge                        |
| `Language`       | id, parent, split date, phoneme inventory, phonotactics, morphology rules, lexicon, sound-change history | One per speech community (§4.6)                                                                                |
| `Lexeme`         | concept, form (segments), origin                                                                         | `Origin` = Inherited(parent) / Borrowed(language, lexeme, date) / Coined(rule, parts) / Extended(from concept) |
| `Practice`       | domain, components (schema slots), prevalence by region, provenance per component                        | E.g. a cuisine practice has staple, processing, cooking method, flavor base, fat, fermentation                 |
| `Artifact`       | domain, practice variant, name (lexeme), canonization date, effects                                      | A practice variant that passes a prevalence threshold becomes a named artifact                                 |
| `ProvenanceEdge` | from (practice component, lexeme, environment layer), to, mechanism, date                                | The edges of the "why?" graph shown in the Codex                                                               |

## 4. Language Engine

### 4.1 Representation

| Option | Description                                                                                            | Pros                                                                              | Cons                                                        |
| ------ | ------------------------------------------------------------------------------------------------------ | --------------------------------------------------------------------------------- | ----------------------------------------------------------- |
| A      | Name generator per culture (syllable tables or Markov chains)                                          | Cheap; common in games                                                            | No etymology, no families, no borrowing; fails Derivability |
| **B**  | **Concept-indexed lexicon of segment strings, evolved by regular sound change, borrowing and coinage** | Real language families, cognates, loanwords and etymologies emerge; moderate cost | Phonology and morphology are simplified                     |
| C      | Full grammar simulation (syntax, inflection, semantics)                                                | Most realistic                                                                    | Expensive; almost all of it is invisible to the player      |

**Recommendation: B**, with word formation (compounding, derivation, diminutives, nominalization) and a few typological parameters (morphological type, word order, tone) carried as metadata. This is the smallest model that passes the Derivability test, and it mirrors how historical linguistics itself reasons: regular correspondences between lexicons (Campbell, 2013).

### 4.2 Lexicon

- **Concept list.** About 400–600 concepts: a Swadesh-type basic vocabulary (body parts, kin, numerals, natural phenomena), a cultural vocabulary (crops, tools, dwellings, kinship roles, rites, metals, offices) and open slots for things the lineage has never met before (new crops, imports, institutions).
- **Segments.** A form is a sequence of segments, each a bundle of phonological features (place, manner, voicing, vowel height, backness, rounding, length; tone as an optional feature). Inventories and phonotactics are generated per proto-language from typological frequencies, so that rare segments stay rare.
- **Stability.** Each concept has a replacement hazard. Frequently used words are replaced more slowly (Pagel, Atkinson & Meade, 2007):

  $$h_c = h_0 \cdot \exp(-\beta \log f_c)$$

  where $f_c$ is the usage frequency class of concept $c$.

- **Borrowability.** Each semantic field has a borrowability $b_c$ calibrated on the World Loanword Database: basic vocabulary is rarely borrowed, while cultural and trade vocabulary is borrowed often; nouns more than verbs (Tadmor, Haspelmath & Taylor, 2010; Haspelmath & Tadmor, 2009).

### 4.3 Regular sound change

- A sound change is a rule `A → B / context` (e.g., `k → tʃ / _ [front vowel]`), drawn from a catalog of changes attested across the world's languages (lenition, palatalization, final devoicing, vowel reduction, nasal assimilation, cluster simplification, tonogenesis from lost codas, ...), weighted by how often each is attested (Campbell, 2013).
- **Regularity.** A change applies to every word that meets its context at once (the Neogrammarian principle). Regular changes arrive as discrete events in time; Hruschka et al. (2015) model them as concerted evolution and find their timing close to a Poisson process. The engine draws change events per language from a Poisson process with rate $\lambda_{sc}$.
- **Rates are not a fixed clock.** Glottochronology with a universal constant rate is rejected; rates vary by concept and by lineage, as in the variable-rate phylogenetic models used for Indo-European and Austronesian (Bouckaert et al., 2012; Gray, Drummond & Greenhill, 2009). The engine is tuned so that simulated cognate retention falls inside the ranges those studies report.
- **Analogy** occasionally levels irregular forms (low-rate exception mechanism), so that not everything is perfectly regular.
- **Population effects.** Languages with many adult second-language learners lose inflectional complexity over time (the "linguistic niche" hypothesis; Lupyan & Dale, 2010). The morphological-complexity parameter drifts down with the share of L2 speakers.

### 4.4 Splits, dialect continua and families

- Speech communities are recomputed each generation as clusters of a contact graph whose edge weights are migration, marriage exchange, trade volume and shared polity membership.
- When a cluster splits, its language forks. Each branch then draws its own sound changes, so after some centuries the branches are dialects and after one to two millennia they are separate languages. Families with recognizable sound correspondences emerge without being authored.
- **Wave model.** Inside a continuum a change can spread to neighboring communities with probability proportional to contact, so isoglosses cross-cut the family tree as in real dialect geography.
- **Intelligibility.** $I(A,B)$ is the share of basic concepts whose forms are cognate and within a normalized edit distance $\theta$. Below $I = 0.5$ two communities need interpreters (§9).

### 4.5 New words: borrowing, calque, coinage, extension

When a lineage meets a concept with no word (a new crop, tool, office or god), four routes compete:

| Route              | Example (real world)                                        | Probability driver                                                                               |
| ------------------ | ----------------------------------------------------------- | ------------------------------------------------------------------------------------------------ |
| Borrowing          | _tomato_ from Nahuatl via Spanish                           | $p = b_c \cdot \text{contact}(S,R) \cdot \text{prestige}(S \mid R) \cdot (1 - \text{purism}_R)$  |
| Calque             | German _Wolkenkratzer_ "cloud-scraper"                      | Bilingual elite, high purism                                                                     |
| Coinage            | descriptive compounds from native morphemes                 | Low contact, high purism, or a state language academy (verb, see [LegalCode.md](./LegalCode.md)) |
| Semantic extension | Spanish _pimiento_ (black pepper) extended to chili peppers | A similar existing concept (same flavor class, shape or function)                                |

Borrowed forms are **nativized**: segments the recipient lacks are mapped to the nearest native segments, and illegal clusters are repaired by the recipient's phonotactics.

**Routes leave fingerprints.** The word a lineage uses for a traded good depends on _who delivered it first_ and _through which channel_. Tea is the classic case: languages that got tea by sea from Min-speaking ports say _te_-type words, while those that got it overland say _cha_-type words (Dahl, 2013). In the game, every exchange channel of [InterRegimeExchange.md](./InterRegimeExchange.md) is also a borrowing channel, so the map of words for a commodity becomes a fossil record of trade routes and protocols.

### 4.6 Contact languages, shift and substrates

- **Contact languages.** A long-lived Port of Trade or Market channel with low mutual intelligibility may spawn a pidgin (a new `Language` with reduced morphology and mixed lexicon); if children acquire it, it becomes a creole.
- **Language shift.** Populations shift toward the language of prestige, the state or the market (rates from bilingualism and status). A shifted population leaves **substrate** traces: some sound changes and a layer of loanwords in the dominant language.
- **Toponymic layers.** Place names are conservative; river names most of all. When a region changes language, old names survive with a probability per name class, nativized into the new language. The map therefore carries archaeological layers of names.

### 4.7 Names of places, people, polities and gods

| Name class     | Formation                                                                                                 | Practice dependency                                                       |
| -------------- | --------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------- |
| Places         | Templates over the lexicon: landform + descriptor ("white river"), founder + "settlement", sacred + place | Substrate survival (§4.6)                                                 |
| People         | Personal name stock from lexicon (virtues, animals, theophoric compounds) + naming system                 | Kinship practice: patronymic, clan name, teknonymy, ...                   |
| Polities       | Ethnonym, dynasty name, capital name or descriptive title                                                 | Regime: "the Realm of X", "the People's ...", "the League of ..."         |
| Deities, rites | Theophoric and ritual vocabulary; can be borrowed with the cult                                           | Religion institutions in [CultureAndReligion.md](./CultureAndReligion.md) |

### 4.8 Writing systems

- Writing emerges where administrative demand is high: redistribution and tributary regimes with large stores to account for, or merchants with many contracts (Information capacity in [RegimeSystem.md](./RegimeSystem.md)). The first systems are logographic or logo-syllabic accounting notations; later scripts are usually borrowed and adapted along exchange and religious channels.
- Script choice affects literacy cost (logographic high, alphabetic low) and therefore information capacity and law codification ([LegalCode.md](./LegalCode.md)).
- Presentation: the player always reads names in a consistent romanization. Generating glyph shapes is out of scope for the TUI prototype (§13).

## 5. Generative Cultural Domains

### 5.1 Common transmission model

Every domain uses the same machinery; domains differ only in their component schema, option sets and fitness terms.

For a practice $P$ of lineage $L$ in region $r$ at generation $t$:

1. **Option set** $O(r,t)$: ingredients, materials and techniques available from local biogeography ([§6](#6-biogeography-and-domestication)), technology and trade.
2. **Copy** (probability $1 - \mu - \eta$): the practice is passed on unchanged.
3. **Innovation** (probability $\mu$): one component $k$ is replaced by an option $o \in O(r,t)$ with probability $\propto \exp(\phi(o)/\tau)$, where $\phi$ = functional fitness (nutrition, cost, climate fit, durability) + **similarity to the existing practice** (path dependence). This is the copy-and-replace model of recipe evolution that reproduces the rank–frequency statistics of real cuisines (Kinouchi et al., 2008).
4. **Borrowing** (probability $\eta \cdot \text{contact}$): one component is taken from a neighbor's practice, weighted by prestige and contact volume (Boyd & Richerson, 1985).
5. **Crisis-driven search**: when a practice carries a health or economic penalty, $\mu$ rises ("necessity"), so maladaptive practices are eventually replaced, but not instantly.
6. **Canonization**: when a variant exceeds a prevalence threshold (e.g., 30% of households in a region for 2 generations), it becomes a named `Artifact` and is named by the language engine (§4.5 routes, applied to the new concept).

### 5.2 Domain catalog

| Domain                            | Generated artifacts                                                           | Environmental inputs                                                          | Inherited / cultural inputs                                     | Grounding                                                                                                                                                                | Gameplay effects                                                                                                                |
| --------------------------------- | ----------------------------------------------------------------------------- | ----------------------------------------------------------------------------- | --------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------- |
| **Cuisine**                       | Staple dishes, breads and porridges, fermented foods, beverages, spice blends | Domesticated crops and animals, fuel, temperature, humidity                   | Cooking techniques, tools (oven, griddle, pot), taboos          | Kinouchi et al. (2008); Ahn et al. (2011) flavor network; Sherman & Billing (1998) spice use vs. temperature; Katz, Hediger & Valleroy (1974) alkali processing of maize | Nutrition and deficiency diseases, famine buffer (storable foods), trade goods, identity markers                                |
| **Dress and textiles**            | Fibers, weaves, garment cuts, dyes, ornaments                                 | Fiber plants and animals, climate, dye sources                                | Weaving technology, draped vs. tailored tradition, status codes | —                                                                                                                                                                        | Cold/heat tolerance for armies and migrants, textiles as major trade goods, sumptuary law ([LegalCode.md](./LegalCode.md))      |
| **Architecture and settlement**   | House forms, roofs, settlement layouts, fortifications, monuments             | Timber, stone, clay, bamboo; snow, rain and seismic load                      | Household structure, defense needs, ritual orientation          | Rapoport (1969) house form and culture                                                                                                                                   | Fire, flood and earthquake losses, siege defense, building cost                                                                 |
| **Kinship, marriage, household**  | Descent, post-marital residence, marriage form, inheritance rule              | Subsistence mode (cattle, plough, irrigation)                                 | Inherited kinship system                                        | Murdock (1967); Holden & Mace (2003) cattle and loss of matriliny; Alesina, Giuliano & Nunn (2013) plough and gender norms                                               | Land fragmentation, succession crises, clan power vs. state (society power), labor supply                                       |
| **Ritual and myth forms**         | Deity names, rites, festivals, sacred places, origin stories                  | Celestial cycles, sacred landforms, dangerous fauna                           | Inherited cosmology motifs                                      | —                                                                                                                                                                        | Pilgrimage routes, food taboos feeding back into cuisine; doctrine dynamics in [CultureAndReligion.md](./CultureAndReligion.md) |
| **Music and dance**               | Instruments, scales, meters, performance forms                                | Bone, cane, gourd, metal, gut or silk strings                                 | Inherited instruments and genres                                | Savage et al. (2015) statistical universals (constraints on what the generator may output)                                                                               | Cohesion, ritual efficacy, diplomatic gifts, propaganda channels                                                                |
| **Visual art and ornament**       | Motifs, styles, media                                                         | Local fauna and flora, pigments, carving materials                            | Inherited motif repertoire, iconoclasm norms                    | —                                                                                                                                                                        | Prestige goods (Gift protocol value), identity markers                                                                          |
| **Calendars, numerals, measures** | Calendar type, numeral base, units of length, volume and weight               | Latitude (seasonality), monsoon timing, agricultural cycle                    | Inherited counting and body-part units                          | —                                                                                                                                                                        | Transaction costs between mismatched measures; standardization as a law verb; calendar drift mistimes sowing until corrected    |
| **Writing**                       | Scripts and literacy practices                                                | Writing materials (clay, papyrus, bamboo, paper)                              | Administrative demand, borrowed scripts                         | §4.8                                                                                                                                                                     | Information capacity, law codification                                                                                          |
| **Medicine**                      | Pharmacopoeia, healing practices, theories of illness                         | Local medicinal flora (e.g., an antimalarial bark only where that tree grows) | Inherited theory, borrowed remedies                             | —                                                                                                                                                                        | Disease mortality, colonization of disease zones                                                                                |
| **Stimulants and intoxicants**    | Beverages, chewing and smoking practices, festive drinking                    | Domesticated psychoactive plants, fermentable staples                         | Ritual use, hospitality norms                                   | Dahl (2013) for naming by route                                                                                                                                          | Commodities, state monopolies (revenue), addiction crises shown through consequences                                            |
| **Gender roles**                  | Division of labor and authority norms                                         | Production technology (plough vs. hoe), warfare type                          | Kinship system                                                  | Alesina, Giuliano & Nunn (2013)                                                                                                                                          | Labor supply, inheritance disputes, reform pressure                                                                             |

### 5.3 Bio-cultural feedback (allowed and forbidden)

- **Allowed:** population-level biological traits with a documented, non-cognitive mechanism that is itself a consequence of culture. The only one modeled is **lactase persistence**: the share of adults who digest milk rises slowly in dairying lineages, which in turn makes dairy-centered cuisine more fit (Gerbault et al., 2011). Disease immunity is modeled as **exposure history** of a population, not as an inherited group trait (see [GeographyAndDivergence.md](./GeographyAndDivergence.md)).
- **Forbidden:** any genetic or innate trait affecting cognition, temperament or "aptitude" of a lineage. Lineages differ only in what they carry: practices, words, institutions.

## 6. Biogeography and Domestication

Real wild species distributions are physical inputs, so they are used as they are; what humans do with them is emergent.

| Element                    | Rule                                                                                                                                                                                                                                                                   |
| -------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Wild progenitors           | Real ranges of the wild ancestors of major crops and livestock (wild wheat and barley, teosinte, wild rice, wild potato, sorghum, yam, taro, aurochs, wild boar, wild horse, wild camelids, ...) are map layers, shifted with paleoclimate                             |
| Domestication as a process | Cultivation → domestication syndrome takes on the order of a thousand years or more (Purugganan & Fuller, 2009; Larson et al., 2014). Probability per region rises with progenitor presence, population density, sedentism and climate stability                       |
| Multiple centers           | Any region where a progenitor grows can domesticate it; independent domestications are normal                                                                                                                                                                          |
| Megafauna                  | Large mammals can be hunted to extinction after human arrival, removing future domesticates; the strength of the human vs. climate driver is a tunable, debated parameter (Sandom et al., 2014) — see [GeographyAndDivergence.md](./GeographyAndDivergence.md)         |
| Diffusion of domesticates  | Spread probability between cells depends on **climatic similarity** (day length, temperature, rainfall regime), not on latitude by rule; the east–west axis effect therefore emerges where it exists (Diamond, 1997; Laitin, Moortgat & Robinson, 2012)                |
| Processing knowledge       | Knowledge how to make a crop safe or nutritious (e.g., alkali treatment of maize, leaching of bitter tubers) is a cultural practice, not a property of the crop. A lineage can have the crop without the knowledge, and suffer for it (Katz, Hediger & Valleroy, 1974) |

## 7. Worked Example: a "Slavic taco"

Scenario: a **Transplant / Replacement** run (§8). A lineage seeded with a Proto-Slavic lexicon and practice set (bookmark c. 500 CE) replaces the population of the Valley of Mexico in 520 CE. The environment, including fields of domesticated maize, beans, squash and chili, stays; the replaced people's practices leave with them. Neighboring regions keep their own lineages.

| Step     | Process                                                 | Result                                                                                                                                | Cause shown in the Codex                                                |
| -------- | ------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------- |
| Seed     | Proto-Slavic seed lexicon and practices                 | \*mlinъ "batter cake" (from the root "to grind"); diminutive suffix \*-ьcь; \*pьpьrь "pepper"; technique "thin cake on a hot surface" | Bookmark seed                                                           |
| 520–560  | Innovation under a new option set (§5.1)                | Maize replaces wheat, rye and buckwheat in the batter cake                                                                            | Maize is the only available flour-yielding staple                       |
| 560–640  | Health shock                                            | Pellagra in maize-dependent households                                                                                                | Maize eaten without alkali treatment (Katz, Hediger & Valleroy, 1974)   |
| 600–680  | Crisis-driven search + borrowing from neighbors         | Lime-soaking of maize adopted; the neighbors' word for it borrowed and nativized                                                      | Contact with a neighboring lineage that kept the practice               |
| 650      | Canonization + word formation                           | The small griddle cake of lime-treated maize is named \*mlinьcь                                                                       | Diminutive of the inherited word for batter cake                        |
| 650      | Semantic extension                                      | Chili is called by the old word for pepper                                                                                            | Same flavor class; no black pepper reaches the Americas                 |
| 700–900  | Regular sound change: weak yers lost, strong yers → _e_ | \*mlinьcь → _mlinec_                                                                                                                  | Change event #3 of the lineage, applied to all words                    |
| 900–1100 | Regular sound change: _ml-_ → _bl-_ word-initially      | _mlinec_ → _blinec_                                                                                                                   | Change event #7                                                         |
| 1200     | Regular sound change: _c_ [ts] → _s_                    | _blinec_ → **_blines_**                                                                                                               | Change event #9                                                         |
| 1300     | Practice variant: folded around beans and chili         | "_blines s peprom_" ("blines with pepper") canonized as a festival food                                                               | Borrowed filling practice + inherited preposition and instrumental case |

The Codex page then reads:

> **blines** — a griddle cake of lime-treated maize, eaten folded around beans and _peper_ (chili).
> **Etymology:** from Valley Slavic _blinec_, earlier _mlinec_, from \*mlinьcь, diminutive of \*mlinъ "batter cake", from the root "to grind". Compare _blin_ in the other branches of the family.
> **Ancestry:** technique "thin cake on a hot surface" (inherited) × maize (local domesticate) × lime treatment (borrowed c. 640 after pellagra) × beans and chili filling (borrowed c. 1300).
> **Convergent with:** flatbread-and-filling dishes of other lineages (in a historical bookmark this list includes the real taco).

Realism notes on the example:

- The engine's output is not this exact word; the table illustrates the mechanism. Each run draws its own change events, so another seed gives another name.
- **Depth matters.** If the transplant happened at 15,000 BP instead of 520 CE, more than ten millennia of sound change and lexical replacement would leave the language unrecognizable as Slavic, as real languages separated that long are. The Codex can still show the chain because the simulation knows it, but no in-world scholar could prove it (§10.2).

## 8. Seeds, Bookmarks and Transplants

| Mode                            | Languages and practices at start                                                                                       | Use                                                               |
| ------------------------------- | ---------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------- |
| **Emergence** (from 300,000 BP) | One generated proto-lexicon and practice set per founding population; real families never appear                       | The main campaign: everything named in the world is generated     |
| **Historical bookmark**         | Seeded with real or reconstructed forms in simplified phonology (e.g., the 1840 bookmark uses real names and cuisines) | Familiar starts; from the start date the same engine evolves them |
| **Transplant: Replacement**     | A chosen seeded lineage replaces the lineage of a chosen region at a chosen date; the environment stays, practices go  | Pure counterfactuals ("what if Slavic speakers lived in Mexico")  |
| **Transplant: Arrival**         | The chosen lineage arrives as migrants beside the incumbents                                                           | Contact, borrowing, shift and creolization counterfactuals        |
| **Own-world bookmark**          | A snapshot of an emergent run is saved as a new start                                                                  | Replaying a generated history from its turning points             |

## 9. Gameplay Effects

| Cultural fact                    | Mechanical effect                                                                                                                                                   | Linked system                                                                                                                  |
| -------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------ |
| Mutual intelligibility $I$       | Administrative friction: information capacity falls with the share of subjects with $I < 0.5$ to the court language; protocol setup costs rise; assimilation slower | Infrastructural power in [RegimeSystem.md](./RegimeSystem.md); protocols in [InterRegimeExchange.md](./InterRegimeExchange.md) |
| Lingua franca / script borrowing | Lowers friction across polities; carries prestige and contamination                                                                                                 | InterRegimeExchange contamination and leakage                                                                                  |
| Cuisine                          | Nutrition (deficiency diseases), storage losses, famine resilience, luxury goods                                                                                    | [Economy.md](./Economy.md), [MapAndPopulation.md](./MapAndPopulation.md)                                                       |
| Dress                            | Cold and heat attrition of armies and migrants                                                                                                                      | [WarAndDiplomacy.md](./WarAndDiplomacy.md)                                                                                     |
| Architecture                     | Disaster losses, siege defense, construction cost                                                                                                                   | MapAndPopulation, WarAndDiplomacy                                                                                              |
| Kinship and inheritance          | Partible inheritance fragments land; impartible inheritance creates landless younger sons (migration, clergy, soldiers); clan strength raises society power         | [LegalCode.md](./LegalCode.md), [RegimeSystem.md](./RegimeSystem.md)                                                           |
| Measures and calendars           | Transaction costs between mismatched systems; standardization verbs                                                                                                 | LegalCode, InterRegimeExchange                                                                                                 |
| Stimulants                       | Commodities, state monopolies, addiction crises                                                                                                                     | Economy, [EventsAndNarrative.md](./EventsAndNarrative.md)                                                                      |
| Ritual, music, art               | Cohesion and legitimacy; Gift protocol values foreign prestige goods by the recipient's own valuation                                                               | [CultureAndReligion.md](./CultureAndReligion.md), InterRegimeExchange                                                          |
| Cultural distance                | $D(A,B) = w_l (1 - I(A,B)) + w_p \cdot \text{practice distance}$ affects trust in protocols, contamination rate and the propaganda value of war                     | InterRegimeExchange, WarAndDiplomacy                                                                                           |

Per regime, the levers differ: a band can only adopt or reject practices by consensus; a tributary court can impose a script and calendar on its administration; a liberal state can fund an academy but cannot command usage; a planning state can run language and diet campaigns with plan targets (and their reporting distortions).

## 10. Heritage Codex (UI)

### 10.1 Contents

- **Artifact page:** romanized name (optional IPA), description generated from the feature vector, ancestry graph, etymology chain with dated change events, environmental inputs, convergent artifacts elsewhere, and gameplay effects with "why?" links.
- **Map overlays:** language families and isoglosses, toponymic layers, distribution maps of house types, staple dishes and kinship systems.
- **Comparison view:** two lineages side by side (shared cognates, borrowed vocabulary by field, shared practices).

### 10.2 In-world knowledge vs. the chronicle

Immersion requires that the ruler knows only what their scholars know; Plausibility requires that every outcome can be traced.

| Option | Description                                                                                                                                               | Pros                               | Cons                                               |
| ------ | --------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------- | -------------------------------------------------- |
| A      | In-world view only: oral tradition without dates in a band; dated records with writing; reconstructed proto-forms only after comparative philology exists | Maximal immersion                  | Many "why?" questions become unanswerable          |
| B      | Omniscient chronicle only                                                                                                                                 | Maximal plausibility               | Breaks immersion; turns culture into a spreadsheet |
| **C**  | **In-world view by default; the omniscient "Chronicle" is one keypress away and visually marked as outside the world**                                    | Both needs met; the player chooses | Requires two renderings of each page               |

**Recommendation: C.** The asterisk notation for reconstructed forms appears in the in-world view only after a "comparative philology" technology exists ([Technology.md](./Technology.md)); before that, in-world etymologies are folk etymologies generated from similarity of forms, which may be wrong (as real ones often were).

### 10.3 Player authorship

| Option | Description                                                                                  | Recommendation                                                       |
| ------ | -------------------------------------------------------------------------------------------- | -------------------------------------------------------------------- |
| A      | All names generated                                                                          | Default                                                              |
| B      | Free rename (cosmetic)                                                                       | Allowed, marked "player-named" in the Codex                          |
| C      | "Coin a term" verb: the state chooses native morphemes for a new concept (language planning) | Included for regimes with an academy or strong infrastructural power |

## 11. Simulation Granularity and Performance

- Languages and practices are tracked per **speech community / lineage-region**, not per pop. Level of detail: a few thousand detailed communities near the player and fewer, aggregated ones elsewhere ([EraProgression.md](./EraProgression.md) LOD).
- The real world has thousands of languages, densest in the tropics, where long growing seasons let small groups be self-sufficient (Nettle, 1999). The contact-graph clustering should reproduce this gradient from ecology, not from a rule.
- Cultural evolution steps once per generation (25 years) in deep time and yearly in later eras.
- Forms are compact segment arrays; derivations for the Codex are recomputed on demand from the stored change history.
- Determinism: a seeded RNG stream per lineage, so the same seed reproduces the same words.

## 12. Validation

| Target                          | Metric                                                                                     | Reference                                    |
| ------------------------------- | ------------------------------------------------------------------------------------------ | -------------------------------------------- |
| Lexical change                  | Cognate retention curves over time within the ranges of variable-rate phylogenetic studies | Pagel et al. (2007); Bouckaert et al. (2012) |
| Borrowing                       | Loanword shares by semantic field in the ranges of the World Loanword Database             | Tadmor, Haspelmath & Taylor (2010)           |
| Linguistic diversity            | More, smaller languages at low latitudes and in high-productivity regions                  | Nettle (1999)                                |
| Morphology vs. population       | Negative relation between speaker population (and L2 share) and morphological complexity   | Lupyan & Dale (2010)                         |
| Cuisine                         | Ingredient rank–frequency distributions similar across simulated cuisines                  | Kinouchi et al. (2008)                       |
| Kinship and gender correlations | Emergent, not scripted: cattle-keeping and loss of matriliny; plough use and gender norms  | Holden & Mace (2003); Alesina et al. (2013)  |
| Music                           | Generated music satisfies the statistical universals                                       | Savage et al. (2015)                         |
| Expert plausibility             | Historical linguists and anthropologists rate random Codex pages for plausibility          | [EvaluationPlan.md](./EvaluationPlan.md)     |

## 13. Realism vs. Abstraction

| Abstraction                                                                                      | Why                                                                                      |
| ------------------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------- |
| Finite concept list (400–600)                                                                    | Real lexicons are far larger; the list covers what gameplay and the Codex need           |
| Simplified phonology (no prosody beyond optional tone and stress position)                       | Enough for regular correspondences and recognizable families                             |
| No syntax or semantics simulation beyond word formation and semantic extension                   | Invisible to the player at high cost                                                     |
| Sound-change catalog weights are approximate                                                     | Attestation frequencies are rough; validation targets are distributional, not per change |
| Practices are feature vectors, not full recipes, patterns or blueprints                          | Gameplay needs function; descriptions are rendered from features                         |
| Only one genetic trait (lactase persistence), modeled as a consequence of culture                | Avoids essentialism; other population differences come from exposure and practice        |
| Romanized names only in the TUI                                                                  | Script glyph generation is a later presentation feature                                  |
| Optional language-model prose for descriptions is **off by default** and never a source of truth | Non-deterministic and unverifiable; the structured artifact is authoritative             |

## 14. Implementation Phases

| Phase | Content                                                                                     | Check                                                                                |
| ----- | ------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------ |
| L1    | `language` module in `histsim_core`: segments, lexicon, sound-change events, forking        | Unit tests: regularity (a change hits every matching word), determinism per seed     |
| L2    | Borrowing, nativization, coinage, semantic extension; exchange channels as borrowing routes | Simulated "tea" test: route of first delivery decides the form                       |
| L3    | Practice engine with cuisine as the first domain; canonization and naming                   | Rank–frequency check (Kinouchi et al., 2008); pellagra test for maize without alkali |
| L4    | Codex tab in the TUI (in-world view and chronicle)                                          | Headless render tests ([UserInterface.md](./UserInterface.md))                       |
| L5    | Remaining domains of §5.2                                                                   | Correlation checks of §12                                                            |

## 15. Proposed Changes to Existing Docs

- [CoreSimulation.md](./CoreSimulation.md): its culture section should point here for languages and concrete artifacts, and to [CultureAndReligion.md](./CultureAndReligion.md) for identity and religion.
- [Overview.md](./Overview.md) §12: add this document and [GeographyAndDivergence.md](./GeographyAndDivergence.md) to the document map.
