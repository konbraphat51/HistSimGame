# Culture, Language, Identity and Religion

> Design draft v0.2. Japanese version: [CultureAndReligion.ja.md](./CultureAndReligion.ja.md). Overview: [Overview.md](./Overview.md)

Related documents: [CoreSimulation.md](./CoreSimulation.md) §2 (summary this document expands), [RegimeSystem.md](./RegimeSystem.md) (legitimacy mix **l**, society power **s**, Governance Lenses), [InterRegimeExchange.md](./InterRegimeExchange.md) (valuation `U_i`, contamination `κ_p`), [Technology.md](./Technology.md), [Economy.md](./Economy.md), [MapAndPopulation.md](./MapAndPopulation.md) (Pops), [LegalCode.md](./LegalCode.md), [WarAndDiplomacy.md](./WarAndDiplomacy.md), [ArtificialIntelligence.md](./ArtificialIntelligence.md), [EventsAndNarrative.md](./EventsAndNarrative.md), [UserInterface.md](./UserInterface.md), [SpaceAndXenology.md](./SpaceAndXenology.md), [ArchetypeCatalog.md](./ArchetypeCatalog.md).

## 1. Purpose and Principles

Culture is the layer that explains why the same institution behaves differently in different societies, and why the same society behaves differently under different institutions. In this game it must do five jobs, each tied to a real mechanism and none of them a free modifier:

1. **Valuation**: what a society wants, refuses and treats as sacred (feeds `U_i` in [InterRegimeExchange.md](./InterRegimeExchange.md)).
2. **Legitimacy**: which kinds of authority people accept (feeds the legitimacy mix **l** and the de jure / de facto tension).
3. **Cohesion and identity**: who counts as "us", and therefore tax compliance, conscription, rebellion and assimilation.
4. **Transmission of knowledge and practice**: cultural complexity, skills and technology depend on population size and connectivity ([Technology.md](./Technology.md)).
5. **Receptiveness**: how strongly exchange contaminates the de facto regime vector.

Design rules that follow from the owner's priority order (realism > immersion > plausibility > entertainment):

- **R1. No essentialism, no racial determinism.** Culture is learned, distributed and changeable (see §2.3 for the binding rules). There is no biological layer under culture. Differences between polities are always explained by ecology, institutions, history and contact, never by innate group traits.
- **R2. Every cultural effect passes through a named channel** (valuation, trust radius → transaction cost, legitimacy, transmission, identity salience). No "+10% because of culture X".
- **R3. The player sees culture the way a ruler of that regime and era could** (§12). Nobody had opinion polls in 1200.
- **R4. Culture is a state variable of Pops and institutions that the player can influence only slowly and indirectly.** There are no "culture points" to spend.

## 2. Representing Culture

### 2.1 Options

| Option | Description                                                                                         | Pros                                                     | Cons                                                                                                                  |
| ------ | --------------------------------------------------------------------------------------------------- | -------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------- |
| A      | Discrete named cultures (as in many strategy games); each Pop has one culture ID                    | Easy to read; easy to map; clear assimilation targets    | Reifies bounded, homogeneous "peoples" (the essentialist error); no hybrids; no gradual change; violates P3           |
| B      | Pure trait vectors per Pop, no names                                                                | Continuous; hybrids and drift fall out; no essentialism  | Opaque to the player; no handle for identity politics; hard to narrate                                                |
| **C**  | **Trait distributions per Pop (B) + language-family tree + emergent named clusters used as labels** | Continuous underneath, legible on top; names follow data | More machinery; labels can mislead if the UI hides the distribution (mitigated by showing variance and "fuzzy edges") |

**Recommendation: C.** The simulation state is B (a distribution of practice dials and a position in the language tree). Named "cultures" are **clusters computed from that state** (single-linkage clustering with a distance threshold) and are re-labelled as the data drifts, so a name is a snapshot, not an entity. Historical names are attached to clusters only when the cluster's location, period and language match a documented group (Seshat, Ethnologue-style data); before writing, generated placeholder names are used, because we do not know what Upper Palaeolithic groups called themselves or what language they spoke. The player can always open the cluster to see its internal spread (§2.3, R5).

```mermaid
classDiagram
  class Pop {
    +size
    +practice_dials : Distribution[12]
    +language_node : LanguageNode
    +identity_salience : Vector[7]
    +religion_adherence : Map~Religion, share~
    +legitimacy_prior : Vector[4]
    +literacy
  }
  class LanguageNode {
    +family_path
    +distance_to(other) : d_L
    +script
    +prestige
  }
  class Religion {
    +doctrine_vector
    +ritual_mode
    +organization
    +scope
  }
  class ClusterLabel {
    +members : Pop[]
    +generated_name
    +historical_name?
  }
  Pop --> LanguageNode
  Pop --> Religion
  ClusterLabel ..> Pop : computed from
```

### 2.2 Practice dials

Each Pop carries twelve **practice dials** in [0, 1], each stored as a mean μ and spread σ (a distribution, not a point). They describe **learned norms of practice and institutions**, not personalities.

| Dial                            | Symbol | Low end → high end                              | Main game consequences                                                         | Basis                                          |
| ------------------------------- | ------ | ----------------------------------------------- | ------------------------------------------------------------------------------ | ---------------------------------------------- |
| Kin intensity                   | K      | Weak kin obligations → clan-centred obligations | Nepotism / reciprocity-solver share; slower state building; marriage alliances | Schulz et al. (2019)                           |
| Trust radius                    | T      | Particularized → generalized trust              | Transaction cost of market exchange, size of viable cooperation circle         | Greif (1994); Nunn & Wantchekon (2011)         |
| Hierarchy acceptance            | H      | Levelling → deference                           | Cost of coercion needed by the elite; leveling response to over-reach          | Boehm (1999)                                   |
| Individual vs. collective duty  | I      | Collective duty → individual rights             | Acceptable property regime, law clauses with low enforcement cost              | Henrich, Heine & Norenzayan (2010)             |
| Time horizon                    | Θ      | Short → long                                    | Saving, investment, sacred long-term projects                                  | Galor (2011) (human capital / fertility shift) |
| Ritual intensity and mode       | P      | Low / imagistic → high / doctrinal              | Cohesion; scalability of religion; fundamentalist potential                    | Whitehouse (2004)                              |
| Openness to outside practice    | O      | Closed → eager learner                          | Technology adoption, receptiveness χ (§10)                                     | Rogers (1962)                                  |
| Boundary strength               | B      | Porous → sharp in-group / out-group             | Assimilation rate, hostility, quarantine strength                              | Barth (1969)                                   |
| Retaliation norms               | V      | Mediation-first → retaliation / honor           | Feud spirals, cost of policing, military recruitment                           | Boehm (1999)                                   |
| Literacy norm                   | Λ      | Oral → literacy widely expected                 | Codified-knowledge retention, bureaucratic capacity, media reach               | Ong (1982)                                     |
| Household and gender-role norms | G      | (varies by dimension; stored as sub-vector)     | Labour-force participation, fertility, inheritance                             | Galor (2011)                                   |
| Sacred–secular orientation      | S      | Pervasive sacred → secular                      | Religious-institution power, valuation premium on sacred goods                 | Norris & Inglehart (2004)                      |

Dial semantics are **era-neutral**: a "high H" Pop in 2500 BCE and one in 1950 differ in institutions around them, not in what the dial means. Dials move through the transmission mechanisms of §4 and through institutional shocks (conquest, famine, schooling, mass media), never directly by player command.

### 2.3 Binding rules against essentialism

| Rule | Statement                                                                                                                                                                                                                                                                                                                                                                                                                  |
| ---- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| R-a  | **No biological or "racial" attribute exists in the simulation's culture or ability code.** Skin colour, ancestry and physical type are not inputs to any formula. Genetic data appears only in the Prologue as population history (admixture with Neanderthals/Denisovans; Green et al., 2010), never as capability.                                                                                                      |
| R-b  | **Distributions, not points.** Within-group spread σ is stored and shown. The UI never displays a single "national character" number; it shows the mean with its spread and the share of the Pop deviating strongly from it.                                                                                                                                                                                               |
| R-c  | **Dials respond to incentives and shocks.** Documented cases show that cultural differences can be historically produced and can fade: lower generalized trust in regions heavily hit by the Atlantic and Indian Ocean slave trades is traced to that history, not to origin (Nunn & Wantchekon, 2011). Maghribi and Genoese merchants held different beliefs because of different enforcement institutions (Greif, 1994). |
| R-d  | **Named cultures are cluster labels (§2.1), may split, merge and end, and appear under many regimes.** The same cluster must be playable as a band, a tributary state or a market economy.                                                                                                                                                                                                                                 |
| R-e  | **Cultural explanations are the last resort in "why did this happen?" traces** ([ProgressionAndBalance.md](./ProgressionAndBalance.md)): the trace must first exhaust geography, institutions, demography and contact. Weber's Protestant-ethic thesis is a cautionary case: later work finds the literacy and schooling channel does most of the work (Becker & Woessmann, 2009).                                         |
| R-f  | **No "good" or "bad" culture and no culture-specific victory bonus.** A dial value is advantageous or costly only relative to a regime, an environment and a protocol.                                                                                                                                                                                                                                                     |

### 2.4 Cultures as lineages (compatibility with the heritage layer)

Underneath the clusters of §2.1, every Pop belongs to one or more **cultural lineages**: a lineage is a line of descent of practice, like a branch of a family tree, with a **heritable trait vector** (dials of §2.2 plus technique repertoires, taste, ritual forms, kin terms) and a parent lineage. Two mechanisms change a lineage:

- **Vertical inheritance with drift and innovation**: a daughter lineage starts as a copy of its parent (after fission, migration or isolation) and diverges by drift and local adaptation.
- **Horizontal borrowing** along channels: traits are copied from other lineages by the biases of §4.1, scaled by contact, prestige and `d_L`. A lineage is therefore a **network-like mosaic** (a tree plus borrowing edges), not a pure tree (Boyd & Richerson, 1985; Mesoudi, 2011).

Consequences: the artifact generator of [LanguageAndHeritage.md](./LanguageAndHeritage.md) reads the lineage (what was inherited and what was borrowed), while ecology and technology decide what can be made locally. Cluster labels (§2.1) are computed from lineages; the lineage is the real unit. Ancestry of culture is not ancestry of biology (rule R-a).

## 3. Language (interface only)

The language engine (proto-languages, regular sound change, daughter languages, borrowing through contact and exchange protocols, etymology traces) and the generative cultural-artifact system (dishes, garments, architecture, rituals, place and person names) are specified in [LanguageAndHeritage.md](./LanguageAndHeritage.md) ([.ja.md](./LanguageAndHeritage.ja.md)); that document also owns cuisine, dress, architecture, kinship and marriage forms, ritual and myth naming, music, visual art, calendars, numerals, measures, writing systems, place and person names, medicine, stimulants, biogeography and domestication, and the Heritage Codex UI. This document is limited to identity, cultural traits as a value space, religion as institutions and doctrine dynamics, ideology, legitimacy, propaganda and media, and the transmission, assimilation and diffusion of identities. This document does **not** duplicate them does **not** duplicate them. It only fixes the interface between the two:

| Quantity (owned by)                                                                 | Used here for                                                                                                                                                             |
| ----------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `d_L ∈ [0,1]` language distance (LanguageAndHeritage)                               | Friction and leakage of every channel, the contact weight `c_pj` in §4.2, the mixing weight in §4.1, the assimilation rate in §6.1, the receptiveness factor in §10       |
| `prestige_L` (LanguageAndHeritage)                                                  | Language shift pressure in §6.1 and the prestige term `Pr` in §4 and §10                                                                                                  |
| Lingua franca / pidgin emergence (LanguageAndHeritage)                              | Triggered by exchange volume in ports of trade and diasporas (§6.2); here only consumed as a drop in channel friction                                                     |
| Writing and standardization (LanguageAndHeritage, [Technology.md](./Technology.md)) | Literacy norm Λ and media reach in §11                                                                                                                                    |
| Cultural lineage (§2.4) and its heritable traits (LanguageAndHeritage)              | Inputs to the artifact generator: the lineage supplies inherited technique, taste and naming material; local biogeography and technology supply the ingredients and tools |

Because the language and artifact layers are generated rather than authored, **no named people or language is hard-wired to a place in the sandbox mode**: a Slavic-speaking lineage placed in the Americas would meet maize and chili and produce its own maize-based dish with an inherited name and culinary technique, which is the intended test of the lineage model below (the artifact mechanics themselves are in LanguageAndHeritage).

## 4. Cultural Transmission

### 4.1 Channels and biases

Each tick, a Pop's trait distribution for dial or practice _x_ is updated by mixing three transmission routes with learning biases (Cavalli-Sforza & Feldman, 1981; Boyd & Richerson, 1985; Henrich, 2016):

| Route      | Source                                                       | Speed  | Controlled by                                           |
| ---------- | ------------------------------------------------------------ | ------ | ------------------------------------------------------- |
| Vertical   | Parents, household                                           | Slow   | Fertility, household norms                              |
| Oblique    | Elders, teachers, clergy, bureaucrats, schools               | Medium | Institutions; **the main lever of the player's regime** |
| Horizontal | Peers and other Pops via exchange channels, migration, media | Fast   | Channel volume, `d_L`, openness O, media reach (§11)    |

| Bias       | Rule                                                                                        | Effect                                                          | Source                                         |
| ---------- | ------------------------------------------------------------------------------------------- | --------------------------------------------------------------- | ---------------------------------------------- |
| Conformist | `Δp = c · p(1−p)(2p−1)` for the frequency _p_ of a variant                                  | Reduces within-group variance, builds between-group differences | Boyd & Richerson (1985); Henrich & Boyd (1998) |
| Prestige   | Copy the practices of high-prestige models; prestige is a function of success and deference | Fast spread of elite and foreign fashions; sacred specialists   | Henrich & Gil-White (2001)                     |
| Success    | Copy variants with observed higher payoff, noisily                                          | Spread of crops, tools, institutions that visibly work          | Boyd & Richerson (1985)                        |
| Content    | Some variants are intrinsically easier to remember and transmit                             | Explains persistence of ritual, myth, kin terms                 | Richerson & Boyd (2005)                        |

Update (mean field, per dial):

```
μ'_p = μ_p + Σ_{s} w_{ps} · (μ_s − μ_p) · (1 + β_prestige · Pr_s) − drift_p
w_{ps} = route_weight · contact_{ps} · (1 − d_L(p,s)) · O_p
```

with `contact_{ps}` from channel volume (exchange, migration, media). σ shrinks under conformity and grows under mixing with distant sources. Cross-Pop transmission is **asymmetric** when prestige is asymmetric (a state's court culture spreads into its periphery more easily than the reverse), which is the cultural analogue of unequal exchange.

### 4.2 Demographic effects on cultural complexity

The cultural repertoire of a Pop cluster (set of skills, techniques, rituals, artifacts; the tacit-knowledge side of [Technology.md](./Technology.md)) is maintained by imperfect copying: each generation, learners copy the best available model but fall slightly short, so complex skills are lost unless enough skilled models exist (Henrich, 2004). Larger, better-connected populations hold more skilled models and more varied variants (Shennan, 2001; Powell, Shennan & Thomas, 2009). Oceanic islands show tool-kit size increasing with population and contact rate (Kline & Boyd, 2010). The relation is contested: a few global tests find weak or no population-size effect on toolkit complexity (Collard et al., 2013; Vaesen et al., 2016), so the game treats population as one driver among several and runs the model on **effective cultural population**:

```
N_e(p) = Σ_j N_j · c_{pj}      (c_pp = 1; c_pj = contact weight 0..1 from channel volume, kin ties, shared language)
dC_p/dt = λ_innov · f(N_e) − δ_loss · C_p / g(N_e, T_p, institutions)
C*_p ≈ C_0 + κ · ln(N_e / N_0)  (equilibrium repertoire; the log form is an illustrative modeling choice)
```

Here `g` increases with trust radius T and with institutions that store knowledge (writing, specialist guilds, schools). Rule-of-thumb numbers (illustrative, labelled as such in the UI help): a foraging band of c. 25–30 (a size seen in ethnographic multilevel band structures; Hill et al., 2011) cannot keep an expert-intensive toolkit alone; a connected network of several hundred to a few thousand can; an isolated island group of a few hundred slowly drops the most difficult skills. This is how the Prologue implements "isolated bands can lose technology" ([EraProgression.md](./EraProgression.md) §2). Loss is never instant; the UI warns when the carriers of a skill fall below the maintenance threshold (see [Technology.md](./Technology.md) §7).

### 4.3 Hybridity and syncretism

When two clusters have sustained contact, new variants appear by recombination (pidgin → creole, syncretic cults, fusion cuisines). The game generates **hybrid clusters** rather than assimilating one into the other by default, with weights set by prestige and by demographic balance. Syncretism between religions (§7.5) follows the same logic.

## 5. Identity Layers

A Pop does not have one identity. It has a **salience vector** over seven layers, and its loyalty and behaviour toward each organization depend on which layer is currently active (Barth, 1969; Gellner, 1983; Anderson, 1983).

| Layer                | Unit of loyalty                        | Typical emergence                                                                                      | Game effects                                                              | Activated by                                |
| -------------------- | -------------------------------------- | ------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------- | ------------------------------------------- |
| Kin / lineage        | Household, lineage, clan               | Always present                                                                                         | Reciprocity, marriage alliances, feuds, nepotism, resistance to tax       | Succession, feud, famine                    |
| Local / community    | Village, band, city quarter, guild     | Sedentism and local institutions                                                                       | Local public goods, commons governance, local revolt                      | Local crises, local assemblies              |
| Ethnic / linguistic  | A cluster seen as "a people"           | Boundary-making with neighbours (Barth, 1969)                                                          | Identity politics, minority claims, migration friction                    | Contact, competition, state classification  |
| Religious            | A confession, church or sangha         | Universal religions                                                                                    | Supra-polity loyalty, crusade/jihad, schism, transnational networks       | Conflict between creeds, persecution        |
| Civic / polity       | The state, city or dynasty             | City-states, republics, states with services                                                           | Taxes, conscription, compliance                                           | Public goods, war, rituals                  |
| National             | An imagined community of strangers     | Print capitalism, mass schooling, mass armies (Anderson, 1983; Gellner, 1983; Hobsbawm & Ranger, 1983) | Mass mobilization, total war, irredentism, nation-state boundary pressure | Newspapers, schools, conscription, conflict |
| Class / occupational | Workers, merchants, peasants, rentiers | Large specialization, wage labour, industrial cities                                                   | Unions, class parties, strikes, revolutions                               | Wage conflict, crises                       |
| Planetary / species  | Earth-born, Mars-born, "Humanity"      | Space era; contact with aliens                                                                         | Colony autonomy, Earth-vs-colony politics, human solidarity vs. aliens    | Light-lag separation, alien contact         |

Salience `s_ℓ` (sums to 1) evolves by:

```
ds_ℓ/dt ∝ (media_reach_ℓ + institutional_investment_ℓ + threat_ℓ) − decay · s_ℓ
```

where `threat_ℓ` is the perceived threat to layer ℓ (rally effect), `institutional_investment_ℓ` is state or church spending that builds the layer (schools, rituals, conscription), and `media_reach_ℓ` comes from §11. Polity loyalty is

```
L_polity = Σ_ℓ s_ℓ · align_ℓ(polity)
```

where `align_ℓ(polity) ∈ [−1,1]` is how well the polity serves layer ℓ (a Pop that is mostly religious-salient and ruled by a polity of a rival creed has strongly negative alignment). `L_polity` feeds compliance, conscription yield and revolt pressure. The same machinery makes **national identity a historical product, not a default**: before print and mass schooling, `s_national` is near zero for nearly all Pops and the player cannot call on it; after, it enables mass mobilization and also makes wars of conquest costlier and peace terms politically harder (see [WarAndDiplomacy.md](./WarAndDiplomacy.md)). Where a **planetary** layer arises, space colonies drift apart from the home polity as light-lag removes shared experience (see [SpaceAndXenology.md](./SpaceAndXenology.md)).

## 6. Assimilation, Acculturation and Diaspora

### 6.1 Acculturation strategies

Acculturation is two-sided (Gordon, 1964; Berry, 1997). The game follows Berry's two questions: does the minority keep its heritage practice, and does it seek contact with the host society? Together with the host society's policy this gives four outcomes.

| Outcome         | Minority orientation           | Host policy it needs                                               | Typical dynamics                                                  |
| --------------- | ------------------------------ | ------------------------------------------------------------------ | ----------------------------------------------------------------- |
| Assimilation    | Drops heritage, joins host     | Open or melting pot                                                | Fast convergence of dials; language shift in 2–3 generations      |
| Integration     | Keeps heritage and joins host  | Pluralist, with minority rights                                    | Slow convergence; hybrid cluster; lower friction on channels      |
| Separation      | Keeps heritage, avoids host    | Segregation or autonomy (e.g. millet-like systems, ghettos, caste) | Parallel institutions; stable but tense; trade via intermediaries |
| Marginalization | Loses heritage and is excluded | Exclusion with forced assimilation                                 | Anomie, grievance, radicalization; high revolt risk               |

Convergence of a minority Pop _m_ toward the host _h_ per tick:

```
dμ_m/dt = a · (μ_h − μ_m),   a = a0 · exposure · (1 − d_L) · (1 − discrimination) · (1 + schooling + urbanization) · (1 − B_m)
```

**Coerced assimilation** (language bans, relocation of children, forced conversion) is allowed as a legal option but, as in history, mostly produces reactance: a share of the Pop raises B and ritual intensity P, so convergence slows and grievance rises. The simulation shows the human consequences (family separation, loss of knowledge carriers, demographic harm) in the trace and in events; it is never presented as an efficient mechanic ([EventsAndNarrative.md](./EventsAndNarrative.md)).

### 6.2 Diaspora and trade networks

Diasporas are minority Pops that maintain ties to a homeland or to coreligionists across polity borders. They are modeled as **nodes in dedicated channels**, following the real pattern of trade diasporas (Curtin, 1984; Cohen, 1997) such as Sogdian, Armenian, Jewish, Gujarati, Hokkien and Hanseatic-era merchant communities.

| Aspect        | Rule                                                                                                                                                                                                                               |
| ------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Trust         | Reputation and coalition enforcement within the diaspora cut friction and fraud on long-distance channels (Greif, 1989); the channel's friction is lower than state-to-state friction at the same distance.                        |
| Knowledge     | Diaspora members carry tacit knowledge and rumors; they are the main carriers of technology diffusion beyond channel volume ([Technology.md](./Technology.md) §6).                                                                 |
| Remittances   | A share of income returns to the homeland: capital flow independent of trade balance.                                                                                                                                              |
| Politics      | A diaspora is a lobby and a contamination conduit for the homeland's regime and religion; hosts treat it as a resource or a threat depending on the regime lens.                                                                   |
| Vulnerability | Visible, mobile and often legally restricted, diasporas bear scapegoating when crises hit. Expulsions and pogroms appear as consequences in the event deck with their human costs, and they destroy the channel and its knowledge. |

## 7. Religion

### 7.1 What a religion is in the model

A `Religion` is a bundle of parameters, not a "faith bonus":

| Parameter           | Meaning                                                                           | Examples                                                                                           |
| ------------------- | --------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------- |
| Scope               | Local / ethnic / state / universal                                                | Animism (local); Shinto-like (ethnic); Roman state cult; Buddhism, Christianity, Islam (universal) |
| Ritual mode         | Imagistic (rare, intense) vs. doctrinal (frequent, routinized) (Whitehouse, 2004) | Initiation rites vs. weekly liturgy                                                                |
| Moralizing strength | How much the supernatural enforces prosocial norms toward strangers               | Local ancestor spirits (low) vs. a moralizing high god (high)                                      |
| Organization        | None / shamans / priesthood / hierarchical church / sangha with monasteries       | Determines institutional power (§8)                                                                |
| Canon dependence    | Oral tradition vs. scripture; scripture needs literacy                            | Raises codification and schism risk                                                                |
| Proselytism         | Intensity of missionary effort and openness to converts                           | Universal missionary religions                                                                     |
| Doctrine vector     | Positions on property, usury, family, violence, hierarchy, knowledge              | Feeds valuation (§9), law (see [LegalCode.md](./LegalCode.md)) and research (§8)                   |
| Legitimacy offer    | Which Weber types it supports for rulers                                          | Divine kingship, Mandate-style conditional doctrine, papal coronation                              |

### 7.2 Developmental stages (not a ladder)

These are recurring forms, and a society can sit in several at once or move in any direction (P3).

| Form                                     | Role in the model                                                                                                               | Real analogue and basis                                                                                     |
| ---------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------- |
| Animism / shamanism                      | Local, imagistic, non-moralizing; ritual specialists have prestige but no hierarchy; knowledge of environment encoded in myth   | Widely documented among foragers; Rappaport (1999)                                                          |
| Ancestor cult                            | Reinforces K and lineage identity; sacral legitimacy of elders; land tenure claims                                              | Shang China, many African and Pacific societies                                                             |
| Chiefly and state cults, divine kingship | Temple or palace redistribution, calendar control, monument building; legitimacy from ritual order                              | Mesopotamian temples, Egyptian kingship, Inca sun cult                                                      |
| Axial-age religions and philosophies     | Transcendent or ethical doctrines, moral universalism, critique of rulers; arise in the first millennium BCE across Eurasia     | Confucian, Daoist, Buddhist, Hindu reform, Hebrew prophetic, Greek philosophy (Jaspers, 1949; Bellah, 1964) |
| Universal missionary religions           | Cross-polity networks; scripture; conversion; supra-ethnic identity layer                                                       | Buddhism, Christianity, Islam, Manichaeism                                                                  |
| Reform and sectarian movements           | Schism, doctrinal purification, new organization, new literacy demands                                                          | Reformation, Wahhabi, bhakti movements                                                                      |
| Secularization and civil religion        | Falling religiosity under existential security and education; transfer of ritual and sacred functions to the nation or ideology | Modern Europe, East Asia (Norris & Inglehart, 2004)                                                         |

### 7.3 Do "big gods" cause large societies? (design decision)

| Option | Model                                                                                                                                                                                                              | Evidence                                                                                                          | Issue                                                     |
| ------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------- |
| A      | Moralizing gods are a prerequisite for large-scale cooperation (hard-coded unlock)                                                                                                                                 | Cross-cultural arguments for the "supernatural punishment" hypothesis (Norenzayan, 2013; Norenzayan et al., 2016) | A tech-tree-like gate that history does not support       |
| B      | Moralizing religion is an effect of social complexity                                                                                                                                                              | Analysis of Seshat data finds complexity precedes moralizing gods (Whitehouse et al., 2019)                       | Overstated if applied universally; ignores later feedback |
| **C**  | **Endogenous co-evolution: moralizing strength is a variable that rulers and clergy adopt when anonymity and scale create the need; once present it lowers enforcement cost (a feedback), and it is not required** | The two literatures disagree on direction and agree there is a relationship                                       | Needs tuning; outcomes vary by seed, which is realistic   |

**Recommendation: C.** Moralizing strength `M` of a state or universal religion lowers the **enforcement cost** of norms toward strangers (raising T), but doctrines with high `M` appear when anonymity (city size, trade volume) crosses a threshold, not by a tech unlock. The game contains polities that scale without it (the model must reproduce documented cases, and calibration checks it against Seshat; Turchin et al., 2015).

### 7.4 Religious adherence dynamics

Each Pop holds adherence shares over the religions present in its region. Conversion probability per tick for Pop _p_ from religion _a_ to _b_:

```
conv_{a→b} = proselytism_b · contact_b · prestige_b · (1 − ritual_commitment_a) · (1 − B_p) · state_support_b − persecution_a→
```

Conversion happens at the elite first when conversion carries material or diplomatic benefits (alliance with a neighbor, access to literate administrators), and spreads through the oblique route. Mass conversion by decree is possible for tributary or absolutist regimes but leaves a **crypto-adherence** share that continues in private. The player sees conversion as reports from clergy and officials, with the lens's usual bias (§12).

### 7.5 Syncretism, schism, heresy and tolerance

- **Syncretism** (Buddhism taking local gods; Roman provincial religion; folk Catholicism) appears when a universal religion with low canon dependence meets a local one with high ritual commitment.
- **Schism** probability rises with canon dependence, ritual mode P, distance from the center (communication delay) and politicized succession of church leaders.
- **Heresy** is a doctrine departing from the canon of an organized church. Whether it is persecuted is a **law decision** ([LegalCode.md](./LegalCode.md)), not a hard-coded behavior. Persecution yields short-term uniformity and long-term costs (flight of mobile skilled minorities, resistance), shown through consequences.
- **Tolerance regimes** (millet-style autonomy, Mughal and Ottoman practice, Roman provincial pluralism, modern liberal freedom of belief) are law clauses with costs and benefits: lower friction and unrest, higher administrative cost, possible loss of the unifying layer.

### 7.6 Secularization

| Option | Theory                                                                                | Rule                                                                              |
| ------ | ------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------- |
| A      | Modernization secularizes automatically                                               | Religiosity falls with income and education                                       |
| B      | Existential security theory (Norris & Inglehart, 2004)                                | Religiosity rises with perceived insecurity; falls with security, welfare         |
| C      | Supply-side competition (Stark & Finke, 2000)                                         | Pluralism increases religious vitality; monopoly produces apathy                  |
| **D**  | **Combination: B as the base, C as a modifier, A as nothing more than a correlation** | Secularization is real in some trajectories, absent in others; there is no ladder |

**Recommendation: D.** Pop religiosity `ρ` follows `dρ/dt = a_ins · insecurity − a_sec · (security + schooling) + a_comp · competition − a_mono · monopoly_inertia`. Wars, famine and rapid inequality increase `ρ`, reversing earlier decline. Religion does not simply disappear: it **changes function** (to ethnic marker, civil religion, ideology). Because the scholarly debate is open, the **UI shows the factors** without an authoritative prediction.

## 8. Religious Institutions and Power in the Regime Vector

A church or temple is not a sixth dimension of the regime vector **R**. It appears in three existing components, where its real effects lie, so no new gate or free modifier is needed.

| Component of R              | What religious institutions contribute                                                                                                                                                                                                                                                                                     |
| --------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Society power **s**         | Decomposed as `s = s_church + s_assemblies + s_guilds + s_press + s_parties + …`. An organized church is the earliest and often the strongest independent organization in the Narrow Corridor argument (Acemoglu & Robinson, 2019), able to constrain rulers (excommunication, interdict, sanctuary, scholarly authority). |
| Ownership mix **o**         | Temple and church estates and endowments (Mesopotamian temple economies, medieval ecclesiastical lands, waqf) are a Commons/Collective share that is neither state nor private; exempt or taxed per law.                                                                                                                   |
| Legitimacy mix **l**        | Churches supply Tradition and sometimes Charisma legitimacy to rulers and can withdraw it (§10); they also compete for it.                                                                                                                                                                                                 |
| Infrastructural power **i** | Clergy provide record-keeping, schooling and communication networks that stand in for bureaucracy (monasteries, madrasas, Confucian examination literati). Literate clergy raise `i` in the early state.                                                                                                                   |

A religious institution has **resources** (land, tithe, donations), **literacy and knowledge monopolies**, **moral authority** (legitimacy), **network** (parishes, orders), and **doctrinal constraints** on law and research. Church–state relations in each regime archetype:

| Archetype                         | Church–state relation                                                                           | Player verbs touching it                                           |
| --------------------------------- | ----------------------------------------------------------------------------------------------- | ------------------------------------------------------------------ |
| Band egalitarianism               | Shamans with prestige but no organization; leveling applies to over-reaching specialists        | Hold rituals; adopt or reject a ritual                             |
| Tributary empire                  | State cult plus priestly bureaucracy; religious authority constrains decrees (tradition)        | Perform state rituals; endow or inspect temples                    |
| Feudal polity                     | Independent church with land, courts and Latin literacy; investiture-style conflicts            | Negotiate with the church; appoint or contest bishops              |
| Theocracy                         | The clergy are the regime; doctrine constrains technology and law (Weber, 1922)                 | Interpret doctrine; call councils; punish heresy                   |
| Mercantile absolutism             | State church, confessional alliance, patronage and censorship                                   | Appoint clergy; tolerate or persecute minorities                   |
| Liberal capitalism / CME          | Separation of church and state in law; churches as voluntary associations and welfare providers | Set legal status of churches; fund or tax them                     |
| Central planning                  | State atheism or tight control; the party takes the role of the church (ritual, ideology)       | Run or restrict religious organizations; run ideological education |
| Cybernetic / algorithmic (future) | New "belief" systems around platforms and AI; traditional religions as one voice among many     | Moderation and transparency rules                                  |

## 9. Culture Shaping Valuation Functions

[InterRegimeExchange.md](./InterRegimeExchange.md) evaluates a deal by `U_i(received) − U_i(given) + S_i > 0`. Culture enters `U_i` through four documented mechanisms.

| Mechanism               | Rule                                                                                                                                                                                          | Examples and basis                                                                                                                                    |
| ----------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| Prestige goods          | `u(g) = u_material(g) · (1 + π_g · Pr_p)`; `π_g` is a symbolic premium that depends on who displays the good and on supply restriction                                                        | Exotic shells and obsidian in Neolithic networks; Kula valuables (Malinowski, 1922); silk; Appadurai (1986); Veblen (1899) on conspicuous consumption |
| Taboos and sacred goods | `u(g) = −∞` for a prohibited good (bans on a food, on interest, on certain materials); sacred goods are **inalienable** in some societies (Weiner, 1992), so they exist in no market protocol | Pork and beef restrictions; religious bans on usury and doctrinal limits on credit contracts                                                          |
| Consumption norms       | Dials Θ, I, G and S shift the share of income saved, the preference for leisure over wage work, and the demand for status goods                                                               | Industrious vs. consumption patterns; time-use debates; Galor (2011) for fertility-quality tradeoff                                                   |
| Sacred spending         | A share `σ_sacred` of surplus is directed to temples, feasts, burial, pilgrimage                                                                                                              | Giza, Angkor, medieval cathedrals; Trigger (1990) on monumental architecture as costly signal of power                                                |

Because `U_i` is society-specific, **trade can be positive-sum from the valuation gap** (the logic already in the exchange framework). The cultural valuation layer also explains failures: a Port of Trade that offers goods which are taboo for the partner fails; a gift that is an insult (or implies an obligation) damages a channel. The UI shows a partner's **known valuation differences as estimates with uncertainty bars**, narrowed by contact, translators, diaspora and (for aliens) xenology.

## 10. Receptiveness to Regime Contamination

The contamination formula in [InterRegimeExchange.md](./InterRegimeExchange.md) §4 uses the protocol coefficient `κ_p`. Culture scales it with a Pop-specific receptiveness factor:

```
κ_eff,p = κ_p · χ_p,   χ_p = clamp( χ_0 · O_p · (1 + β_pr · Pr_partner) · (1 − β_B · B_p) · (1 − d_L) · (1 + β_h · homophily), 0.2, 2.0 )
```

where `Pr_partner` is the partner's prestige, `homophily` measures shared practice and `d_L` is language distance. `χ` is computed **separately for elites and for masses**, since elite receptiveness (imitating a prestigious foreign court) and mass receptiveness (adopting foreign goods and fashions) differ and have different consequences: in many historical cases, elites adopted foreign practices and generated a backlash from groups left out.

**Backlash mechanism.** When realized contamination in a window exceeds a tolerance `θ_p` (set by B and by the share of Pop that perceives loss of standing), a **revivalist or nativist movement** spawns with a program that is itself culture-specific (restoration of tradition, doctrinal purification, selective adoption such as the Meiji-era "Japanese spirit, Western technology" slogan, wakon yōsai). Whether it succeeds depends on the strength of the group that perceives loss of standing (a society-power component), the regime's lens and external pressure. Backlash is a core crisis type of contamination, tying cultural reaction to the legitimacy tension between de jure and de facto regime.

## 11. Media and Communication Technology

Media technology is a **meta-technology** ([Technology.md](./Technology.md) §9) because it changes the rules of identity, legitimacy and control.

| Era of medium                                | Reach `R`                   | Who controls it                           | Cultural effects in the model                                                                                                                                                                             | Basis                             |
| -------------------------------------------- | --------------------------- | ----------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------- |
| Orality (all pre-writing)                    | Face-to-face, a few hundred | Everyone; elders, bards                   | Knowledge held in memory and ritual; high drift in oral tradition; limited standardization                                                                                                                | Ong (1982)                        |
| Writing (from c. 3400 BCE)                   | Literate elite, via copies  | Scribes, priests, state                   | Records, law codes, scripture; administrative reach (`i`); religious canon; elite literature                                                                                                              | Innis (1950)                      |
| Alphabet and paper (c. 1000 BCE–1st c. CE)   | Larger literate groups      | Religious and state elites, merchants     | Cheaper literacy; trade correspondence; bureaucratic examination                                                                                                                                          | —                                 |
| Printing (Europe c. 1450; East Asia earlier) | Thousands per edition       | Printers (commercial), states, churches   | Vernacular standards, religious controversy, scientific correspondence, national identity (Eisenstein, 1979; Anderson, 1983); press cities grew faster (Dittmar, 2011)                                    | Eisenstein (1979); Dittmar (2011) |
| Telegraph and mass press (1840s–)            | Nations in real time        | Agencies, states, publishers              | Shorter command delay; national public opinion; wartime propaganda                                                                                                                                        | —                                 |
| Radio, film, TV (1920s–)                     | Entire populations          | States or broadcasters (regime-dependent) | Mass persuasion, shared national culture; effects on voting where media are independent vs. captured (Enikolopov, Petrova & Zhuravskaya, 2011)                                                            | Enikolopov et al. (2011)          |
| Internet and platforms (1990s–)              | Global, many-to-many        | Platforms, states (filtering), users      | Lower cost of organizing for opposition and for the state; fragmentation and echo-chamber effects are debated, so the model uses **network-structure parameters, not a built-in "polarization" constant** | —                                 |
| AI-mediated media (future)                   | Personalized                | Platform and model owners; states         | Persuasion at scale; credibility crises; new censorship tools                                                                                                                                             | —                                 |

Effects flow into the model through four parameters of each medium _m_: **reach** `R_m`, **cost** `c_m`, **control concentration** `κ_m` (how few actors decide content) and **many-to-many capacity** `μ_m`. The player-relevant outputs: identity salience (§5), the speed of horizontal transmission (§4), the cost of censorship (§12) and the **organizational capacity of society** (a component of **s**, since opposition can coordinate faster where `μ_m` is high).

## 12. Propaganda, Censorship and Information per Regime

Information control is a **regime-specific verb set** with a real cost and a real information penalty to the player.

| Archetype                 | Propaganda and control tools                                                                                         | Typical limits and blowback                                                                              |
| ------------------------- | -------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------- |
| Band egalitarianism       | Gossip, ridicule, ostracism (leveling) controls would-be dominators; stories and songs transmit norms                | Cannot suppress dissent beyond the group; exit is easy                                                   |
| Tributary empire          | State ritual, edicts, calendars, temple networks, examination curricula, selective patronage                         | Low infrastructural power: reach is bounded by roads and literacy; local religion routinely persists     |
| Feudal polity             | Church preaching, heraldry, courtly culture; index and licensing by the church (the Index of Prohibited Books, 1559) | Fragmented; each lord is a separate filter                                                               |
| Theocracy                 | Doctrinal enforcement, inquisitorial courts, control of schooling                                                    | Research constraint: doctrine limits what knowledge may be sought (§8, [Technology.md](./Technology.md)) |
| Mercantile absolutism     | Licensing and privileges for printers, royal academies, state churches                                               | Smuggled print and pamphlets; flight of printers                                                         |
| Liberal capitalism        | Commercial media; law-bounded libel; wartime information offices (e.g. US Committee on Public Information, 1917)     | Competing narratives; credibility loss from visible manipulation                                         |
| Central planning          | Party agitation, state press, pre-publication censorship (the Soviet Glavlit, from 1922), education                  | **Preference falsification** and upward-biased reports; the player is also misled (below)                |
| Corporatist authoritarian | Controlled organizations and media combined with selective tolerance                                                 | Credibility debt; elite fragmentation                                                                    |
| Cybernetic (future)       | Algorithmic filtering, real-time sentiment monitoring                                                                | Opacity; backlash against surveillance                                                                   |

Modern censorship can be targeted rather than blanket: documented practice allows criticism but suppresses collective-action content (King, Pan & Roberts, 2013), which the model represents as separate filters for _expression_ and _coordination_.

**Propaganda mechanics.** Legitimacy effect per tick is `Δl = reach · credibility · (1 − counter_narrative) · σ_target`, with credibility `cr` updated as

```
cr' = cr − γ · gap_claim_reality + ρ · verified_success
```

so propaganda that conflicts with lived experience (the de jure / de facto gap) accumulates **credibility debt** and eventually collapses faster than if it had never been used. This is a direct causal explanation the player can inspect.

**Preference falsification** (Kuran, 1995): in regimes where expressing dissent is punished, **reported support** diverges from **true support**. The lens gives the player reported support (with the regime's usual bias; see [RegimeSystem.md](./RegimeSystem.md)), while the hidden state determines what happens when a trigger event lowers the cost of speaking up. Sudden revolutions then look like surprises, as they historically did, but the trace can show the accumulated hidden variable afterward.

## 13. Ideology as Culture

Ideologies (liberalism, socialism and communism, nationalism, conservatism, fascism, anarchism, fundamentalisms, environmentalism, technocracy, and later forms) are **cultural packages carried by organizations**, not irreversible stages. Each ideology is a vector over the practice dials plus a program (positions on the Law clauses in [LegalCode.md](./LegalCode.md)), spread through organizations (parties, unions, churches, presses, networks). It is adopted by **Pops** by the transmission rules of §4, with prestige and success biases acting strongly on the intelligentsia.

| Ideology family                            | Typical carriers                    | Typical dial bundle (illustrative)               | Main effects                                                                                                                                    |
| ------------------------------------------ | ----------------------------------- | ------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------- |
| Liberalism                                 | Merchants, professions, press       | High I and T, medium H, high O                   | Pressure toward legal-rational legitimacy, property rights, market allocation; raises `s`                                                       |
| Socialism, labor                           | Unions, parties, cooperatives       | Collective I, low H, medium B                    | Class identity; pressure toward redistribution and collective ownership; strikes                                                                |
| Nationalism                                | Schools, press, army, intellectuals | High B, ethnic or civic salience raised          | Mass mobilization, state building and secessionism (Gellner, 1983; Anderson, 1983)                                                              |
| Conservatism                               | Landholders, clergy, rural Pops     | High H, high tradition legitimacy                | Slows legal change; defends inherited institutions                                                                                              |
| Fundamentalism                             | Reactive movements within religions | High P, high B, doctrinal literalism             | Appears when rapid modernization threatens status; selective embrace of technology with rejection of its social context (Marty & Appleby, 1991) |
| Fascism and authoritarian ultranationalism | Paramilitary parties in crisis      | Very high B, charisma legitimacy, anti-pluralism | Arises from economic crisis plus mass mobilization; the game shows its human consequences and not an optimal path                               |
| Technocracy                                | Engineers, planners, AI advisors    | High trust in expertise                          | Planning capacity; opacity risk                                                                                                                 |

An ideology has **adoption conditions**: material grievance, available organization, communication medium and available cadres. It does not simply "appear in era N" like a tech; its earliest appearance date in the historical scenario is the earliest date at which it is documented, and its spread in a counterfactual run depends on the above. A government can promote, tolerate or repress an ideology; repression has costs through the information mechanics in §12.

## 14. Legitimacy Beliefs and Weber's Types

The legitimacy mix **l** (Tradition / Charisma / Legal-rational / Performance; [RegimeSystem.md](./RegimeSystem.md) §3) is aggregated from the Pops' **legitimacy priors**, which culture and religion set, and from the experience of the regime:

| Weber type (1922) | Cultural source                                                                          | Rises with                                                        | Falls with                                              | Example cultural forms                                                 |
| ----------------- | ---------------------------------------------------------------------------------------- | ----------------------------------------------------------------- | ------------------------------------------------------- | ---------------------------------------------------------------------- |
| Tradition         | Ancestor cult, dynastic continuity, sacred kingship, custom                              | Ritual continuity, dynastic age, heritage stock (§15)             | Rapid change, discredited ritual, humiliating defeat    | Divine right, dynastic cult, caste order                               |
| Charisma          | Prophetic or heroic figures, personalized ties                                           | Victories, miracles or visible success, mass media (radio and TV) | Failure, routinization (succession), loss of the leader | Prophets, warlords, revolutionary leaders                              |
| Legal-rational    | Faith in procedures and written law                                                      | Predictable and fair law, literacy, courts, stable administration | Visible corruption, arbitrary exceptions                | Constitutionalism, bureaucratic ethos                                  |
| Performance       | Pop expectation of output (harvest, wages, security) (Easton's "specific support", 1965) | Growth, order, victories, public goods                            | Crises, expectations rising faster than delivery        | Mandate-of-Heaven-style conditional doctrine; modern growth legitimacy |

Easton's distinction (1965) between **specific** support (for outputs) and **diffuse** support (a reservoir of goodwill from tradition and identification) explains why regimes with a large reservoir survive bad harvests. The simulation stores both: the reservoir drains slowly under repeated failure and refills slowly. **Doctrines of conditional rule** (e.g. Mandate-of-Heaven) make performance failure directly threaten tradition-based legitimacy; doctrines of unconditional divine right do not, but make rebellion revolutionary in kind.

## 15. Cultural Production

Cultural production (art, architecture, monuments, music, literature, scholarship, games, media content) builds a **cultural capital stock** `K_c(polity or city)` with outputs the model can trace.

| Output                           | Mechanism                                                                                                              | Basis                                              |
| -------------------------------- | ---------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------- |
| Legitimacy (Tradition, Charisma) | Monuments and rituals signal power and continuity; costly signaling                                                    | Trigger (1990)                                     |
| Prestige and soft power          | Attractiveness raises the partner's prestige-bias term `Pr` in §4 and §10, increasing willingness to imitate and trade | Nye (2004)                                         |
| Cohesion                         | Shared texts, songs, festivals raise `s_ℓ` for the target identity layer (§5)                                          | Anderson (1983)                                    |
| Export goods and talent pull     | Luxury crafts, books, performance attract trade and migrants of skill                                                  | Silk, porcelain, Gandharan art, Renaissance courts |
| Knowledge storage                | Libraries and archives raise `g(N_e, T, institutions)` in §4.2                                                         | —                                                  |
| Social outlet                    | Festivals and games relieve stress; subversive art carries dissent in censored regimes                                 | —                                                  |

**Production by regime** (who pays and who decides): band (songs, rock art, ritual objects embedded in daily life, no specialized patrons); tributary (state monuments built by corvée and tribute, court literature); feudal (cathedrals, illuminated manuscripts, courts); absolutism (court art, academies, the patronage competition among states); liberal capitalism (market for culture, copyright, mass entertainment, public museums); planning (state patronage and ideological requirements such as socialist realism, mass-access culture); commons/post-scarcity (open creation, reputation systems). Spending carries an **opportunity cost** from surplus that could build granaries or fleets, a real tradeoff the player is shown, not a free bonus.

**Heritage stock** decays through neglect and is destroyed by war, iconoclasm or fire. Loss damages Tradition legitimacy and identity, and loses knowledge (see [Technology.md](./Technology.md) §7). Heritage is also a **contested resource**: restoration, looting and repatriation become diplomatic issues.

## 16. How the Player Perceives Culture (Lenses)

Each lens gives a different view of the same simulated state. No lens shows hidden variables (`s_ℓ`, `σ`, true legitimacy).

| Lens                  | What the player sees                                                                                                                                                     | Resolution and bias                                                                                               |
| --------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------- |
| Band egalitarianism   | Mood words (restless, content), songs and stories about neighbours, who is quarrelling; dreams, omens reported by shamans; language through who can talk to whom         | Qualitative; local; neighbor culture arrives as rumor, often wrong                                                |
| Tributary empire      | Temple registers, festival calendar attendance, census categories (the state's classification affects who counts as what; Scott, 1998), reports of governors and priests | Rounded and stale; categories are the state's, which **distorts** identity (the census makes groups)              |
| Feudal polity         | Relations of lords and church, sermons, tithes, complaints; heraldry and prestige at court                                                                               | Through intermediaries; biased toward elites                                                                      |
| Theocracy             | Doctrinal register of schools and orthodoxy ratings, inquisitorial reports                                                                                               | Orthodoxy shown, dissent hidden                                                                                   |
| Mercantile absolutism | Pamphlets, ambassador reports, salons, licensing records                                                                                                                 | Elite and urban skew                                                                                              |
| Liberal capitalism    | Press tone, surveys (representative polling only from the 1930s; Gallup 1935), consumption statistics, election results                                                  | Exact numbers with sampling error shown; the stress is on **what is measured**, which is not what is meant        |
| Central planning      | Party and "mass line" reports, ministry statistics, letters of complaint                                                                                                 | Upward-biased; preference falsification (§12)                                                                     |
| Cybernetic (future)   | Real-time sentiment analysis, network maps                                                                                                                               | High resolution, low meaning; AI summaries add opacity ([ArtificialIntelligence.md](./ArtificialIntelligence.md)) |

Pre-modern sources of knowledge are real figures in the game: **informants, chroniclers, missionaries, ambassadors, merchants, translators**. Each has a bias and an agenda, and the player can invest in better ones. Unfamiliar cultures are **estimated with large variance** until contact accumulates (the same mechanism as the alien valuation variance in [EraProgression.md](./EraProgression.md) §5, and the same discipline of [InterRegimeExchange.md](./InterRegimeExchange.md)). **UI touchpoints** (see [UserInterface.md](./UserInterface.md)): a "Peoples and Beliefs" map layer (clusters as fuzzy shaded areas, not borders), an identity-salience stack for a Pop, a legitimacy-source bar, a language-distance matrix, a religion tab with institution ownership of land and literacy, a "why did this change?" cultural trace.

## 17. Interactions with Other Systems

| System                                                        | Interaction                                                                                                                                              |
| ------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Economy ([Economy.md](./Economy.md))                          | Valuation (§9); trust radius T → market friction; K → share of reciprocity; sacred spending; religious estates; diaspora remittances                     |
| Technology ([Technology.md](./Technology.md))                 | Cultural complexity and tacit knowledge (§4.2); openness O → adoption; doctrinal limits; media technologies (§11); diaspora as carriers                  |
| Law ([LegalCode.md](./LegalCode.md))                          | Customary law = culture before writing; clauses on religion, language, citizenship, education; enforcement cost depends on dial alignment                |
| War ([WarAndDiplomacy.md](./WarAndDiplomacy.md))              | Identity layers set recruitment and morale; religious and ethnic casus belli; occupation difficulty; the cost of peace terms that conflict with identity |
| AI ([ArtificialIntelligence.md](./ArtificialIntelligence.md)) | AI polities act on the same dials and priors; no hard-coded "personality" per civilization                                                               |
| Events ([EventsAndNarrative.md](./EventsAndNarrative.md))     | Schisms, revivals, famines of faith, cultural florescence, persecution consequences, first contact stories                                               |
| Space ([SpaceAndXenology.md](./SpaceAndXenology.md))          | Planetary identity layer; colonial charters; alien culture as unknown dials and hidden axes                                                              |

## 18. Edge Cases

- **Conquest by a culturally dominant minority** (a nomadic elite ruling farmers): the elite's dials are shown separately from the Pop majority; elites tend to assimilate to the ruled population in practice (the pattern of many conquest dynasties) unless the regime enforces separation.
- **Multi-religious Pops:** adherence shares can overlap through dual practice (e.g. household shrine plus state cult).
- **Pre-writing religion:** no scripture; schism by drift, not by dispute.
- **Colonies:** transmission with high light-lag drifts faster than the metropole; charters can lock formal institutions but not practice.
- **Forced migration and slavery:** modeled through the demographic and consequence layers (see [MapAndPopulation.md](./MapAndPopulation.md)); it destroys kin and trust networks, and its long-run legacy on T is shown, but it is never offered as an optimized mechanic.
- **Imposed culture on aliens or vice versa:** treated by xeno-protocols; contamination rules apply to unknown dials with large variance.

## 19. Realism vs. Abstraction

| Abstraction                               | Why                                                                                          | Grounding retained                                                                       |
| ----------------------------------------- | -------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------- |
| Twelve practice dials                     | A tractable summary of the dimensions that the simulation needs; real culture is much richer | Each dial maps to a documented mechanism (valuation, trust, law, etc.)                   |
| Mean-field transmission with distribution | Individual-based cultural evolution at world scale is infeasible                             | Biases from the formal literature                                                        |
| Named clusters as labels                  | The player needs names; pre-writing names are unknown                                        | Computed from state; placeholders before the documentary record                          |
| Weber types as four-vector                | Needs a measurable aggregate                                                                 | Weber (1922) plus Easton (1965) specific/diffuse support                                 |
| Religion as a parameter bundle            | Doctrinal detail is beyond scope; players must not be asked to judge theology                | Parameters follow comparative-religion typologies                                        |
| Illustrative numbers in §4.2              | Empirical dependence of complexity on N is contested                                         | Flagged as modeling choice; sensitivity runs in [EvaluationPlan.md](./EvaluationPlan.md) |

## 20. Proposed Changes to Existing Docs

- [CoreSimulation.md](./CoreSimulation.md) §2: replace the three-line culture summary with a link to this document; note that `Pop.culture` becomes `practice_dials + language_node + identity_salience`.
- [RegimeSystem.md](./RegimeSystem.md) §3: record that society power **s** is a sum of named organized components (church, assemblies, guilds, press, parties, unions), so that religious institutions need no extra dimension; and that **l** is aggregated from Pop legitimacy priors (§14).
- [InterRegimeExchange.md](./InterRegimeExchange.md) §4: replace constant `κ_p` by `κ_eff = κ_p · χ` (§10); add `Pr_partner` as a channel property.
- Prototype (`Crates/HistSimCore`): `Pop.culture: u32` should become a struct (dials, language, salience) before the exchange code uses valuation.

## 21. Open Questions

1. Is twelve the right number of dials? Calibrate by checking that scenario runs reproduce documented cases (Seshat) without adding dials.
2. Should the identity salience vector be shared per Pop or per social stratum (elite vs. mass), as for receptiveness?
3. How to present "unknown" cultural information in the UI without the sense of a broken game?
