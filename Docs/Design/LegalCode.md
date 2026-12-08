# Legal Code System

> Design draft v0.2. Japanese version: [LegalCode.ja.md](./LegalCode.ja.md). Overview: [Overview.md](./Overview.md)

## 1. Purpose and Scope

[CoreSimulation.md](./CoreSimulation.md) §5 sketches law as a set of clauses across domains with enforcement cost and de jure / de facto tension. This document specifies the whole system: the data model, the clause options in 15 domains, how clauses set the _de jure_ regime target, how infrastructural power limits enforcement, how power holders comply (or do not), legitimacy tension, customary versus written law and codification events, constitutions and courts, the law-change procedure of each archetype ([ArchetypeCatalog.md](./ArchetypeCatalog.md)), unintended consequences, cross-border law, colony charters in the space era, and the player's experience of law-making under each regime.

Design priority (owner): realism > immersion > plausibility > entertainment. Consequences:

- A law is not a switch that changes numbers. It is a **claim of the ruling coalition on future behavior** whose effect depends on who enforces it, who benefits, and what the population already believes (North, 1990; Acemoglu & Robinson, 2006).
- The player sees the law as a ruler of that regime and era would: a band proposes to the fire; a tributary emperor reads memorials; a parliament member counts votes.
- Every outcome has a trace: "why did the tax fall short?" is answered by compliance, exemptions and detection, not by a hidden roll.

## 2. Representing Law — Options

| Option | Description                                                                                                                                   | Pros                                                                                              | Cons                                                                                |
| ------ | --------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------- |
| A      | **Toggles**: each law is on or off, with fixed modifiers                                                                                      | Simple; readable                                                                                  | Gamey; no gradient, no enforcement, no loopholes; contradicts the realism priority  |
| **B**  | **Option ladders with parameters**: each domain has ordered clause options plus continuous parameters (strictness, reach, exemptions, agency) | Captures gradients and enforcement; maps to the regime vector; works from custom to constitutions | More data; needs a good UI                                                          |
| C      | **Rule DSL**: the player writes rules as executable code                                                                                      | Maximum freedom; fits the future "rule editor"                                                    | Unreadable for early eras; impossible to explain without a compiler of consequences |

**Recommendation: B for all eras, with C as a late-game UI layer (post-scarcity commons, algorithmic technocracy) that compiles into B's clause structure.** Executable rules therefore never bypass the simulation: they produce clauses (with enforcement agencies and compliance) like any other law. This keeps one consequence engine, one trace system and one AI.

## 3. Data Model

### 3.1 Clause and code

A **clause** is the atomic unit of law.

| Field        | Meaning                                                                                                        |
| ------------ | -------------------------------------------------------------------------------------------------------------- |
| `domain`     | One of the 15 domains (§4)                                                                                     |
| `option`     | An option from the domain's ladder (e.g. `PR6 Private freehold`)                                               |
| `θ`          | Strictness / intensity, 0..1 (e.g. tax rate band, strength of a prohibition)                                   |
| `scope`      | Groups and regions covered (e.g. nobles exempt; only the capital province)                                     |
| `exempt`     | Explicit exemptions, plus **de facto exemptions** that emerge (§6.2)                                           |
| `agency`     | The organ that enforces it: elders, stewards, officials, courts, police, party cadres, algorithms              |
| `origin`     | `custom`, `decree`, `statute`, `charter`, `treaty`, `imposed` (forced by a victor), `executable` (rule-editor) |
| `enacted_at` | Tick; older clauses build habit and lower enforcement cost; very old unenforced clauses become dead letters    |
| `shield`     | Constitutional entrenchment level (0 = ordinary; higher = harder to change; §10)                               |

A **legal code** is the set of clauses a polity holds. Different scopes in one polity may hold different codes (special zones, vassals, colonies, communities of different faith).

### 3.2 Executable rules (future UI)

In the post-scarcity commons and the algorithmic technocracy the player edits _rules_ in a structured editor (conditions, resources, quotas, exceptions). On commit the editor emits clauses with `origin = executable` and an `agency` that is an algorithmic steward. The simulation then applies the same enforcement, compliance, and loophole logic. Two differences: enforcement cost is low and detection is high (E4, §6.1), but **specification errors** appear — the rule does what it says, not what was intended (Lessig, 1999 on code as law), so unintended consequences are driven by the gap between the written specification and the designer's intent ([ArtificialIntelligence.md](./ArtificialIntelligence.md)).

### 3.3 Enactment pipeline

All procedures follow the same pipeline; archetypes differ in which stages exist, who holds a veto, and how long each takes (§9).

```mermaid
flowchart LR
  I["Initiate<br/>(who may propose)"] --> D["Draft"]
  D --> C["Consult / bargain"]
  C --> V["Decide<br/>(veto players)"]
  V --> P["Promulgate<br/>(delay, legibility)"]
  P --> M["Implement<br/>(agency, resources)"]
  M --> E["Enforce and comply"]
  E --> A["Audit and revise"]
  A --> I
```

## 4. Law Domains and Clause Options

Notation for the **R\* effect** column: the change to the de jure regime target at `θ = 1` and full reach, only the largest components are listed. Components: allocation `Rec / Red / Mkt`, ownership `Com / Pri / Sta / Col`, `d` despotic power, `s` society power, legitimacy `Tra / Cha / LR / Per`. Infrastructural power `i` is **never set by law**: it is built by investment and attention, and law only _requires_ it (§6.1). Enforcement classes **E0–E4** are defined in §6.1. Era entries are the earliest realistic period; prerequisites such as writing, registries and courts are enforced by the simulation, so a clause that needs records is unavailable before them.

Historical analogues are illustrative, not templates. Options with harm to people (slavery, camps, coercive demographic policy) follow the content policy: they exist because history cannot be honestly represented without them, but each carries convex long-run costs and visible human consequences in the ledgers, and none is an optimal path.

### 4.1 Property (PR)

| ID   | Clause option                              | Prerequisite / era          | R\* effect                                 | Enf. | Analogue                                                                                    |
| ---- | ------------------------------------------ | --------------------------- | ------------------------------------------ | ---- | ------------------------------------------------------------------------------------------- |
| PR1  | Customary use-rights (commons by custom)   | Any                         | Com +.10, Rec +.10                         | E0   | Band territories; managed commons (Ostrom, 1990)                                            |
| PR2  | Chiefly stewardship of land and fisheries  | Chiefdom                    | Com −.10, Sta +.10, Red +.10               | E1   | Polynesian chiefly tenure                                                                   |
| PR3  | Periodic communal redistribution of land   | Village communes            | Col +.20, Com −.10, Pri −.10               | E1   | The Russian mir (repartitional commune)                                                     |
| PR4  | Crown ownership with tenure grants         | Administration, records     | Sta +.25, Pri −.10, Red +.10               | E2   | Equal-field system (Northern Wei to Tang)                                                   |
| PR5  | Conditional tenure (fief) with service     | Feudal bonds                | Pri +.10 (conditional), Sta −.05, Tra +.10 | E1   | Western European fiefs                                                                      |
| PR6  | Private freehold, alienable                | Courts, contracts           | Pri +.25, Mkt +.15, Com −.15               | E2   | Roman dominium; English enclosure                                                           |
| PR7  | Titled and registered property (cadaster)  | Surveying, registry         | Pri +.10, Mkt +.10, LR +.10                | E3   | Torrens title (South Australia, 1858); Napoleonic cadastre; de Soto (2000) on formalization |
| PR8  | Collective farms and cooperatives          | Party-state, administration | Col +.40, Pri −.40, Red +.15               | E3   | Soviet collectivization (from 1929)                                                         |
| PR9  | State ownership of the means of production | Central administration      | Sta +.50, Pri −.50, Red +.30               | E3   | Soviet nationalizations (from 1917)                                                         |
| PR10 | Self-managed social property               | Council institutions        | Col +.40, Sta −.10, s +.10                 | E2   | Yugoslav social ownership                                                                   |
| PR11 | Intellectual property regime               | Printing, courts            | Pri +.05, Mkt +.05                         | E3   | Venetian patent statute (1474); Statute of Anne (1710)                                      |
| PR12 | Data and compute property or data commons  | Information era             | Pri ± .10 or Com + .10                     | E4   | GDPR (2018) on personal data; open-data regimes                                             |

Property is the clause family with the strongest effect on **o** (Demsetz, 1967). Registration clauses are cheap to write and expensive to enforce: PR7 requires E3 infrastructure, which a tributary empire with `i = 0.3` cannot supply (§6.1).

### 4.2 Labor and status (LB)

| ID   | Clause option                                   | Prerequisite / era                     | R\* effect                          | Enf. | Analogue                                                                    |
| ---- | ----------------------------------------------- | -------------------------------------- | ----------------------------------- | ---- | --------------------------------------------------------------------------- |
| LB1  | No fixed status; age/sex roles by custom        | Any                                    | Rec +.10, s +.10                    | E0   | Foraging bands                                                              |
| LB2  | Rank by kin and age with obligations to a chief | Chiefdom                               | Red +.10, d +.05                    | E1   | Ranked societies                                                            |
| LB3  | Corvée labor obligation                         | State administration                   | Red +.15, d +.10                    | E2   | Egyptian and Inca (mit'a) labor levies                                      |
| LB4  | Bondage to land (serfdom)                       | Agrarian, labor-scarce, coercive elite | d +.10, s −.10, Pri/Col conditional | E2   | Russian serfdom (codified 1649); manorialism. Model: Domar (1970)           |
| LB5  | Chattel slavery                                 | Plantation or slave-trade economy      | d +.10, Mkt ± (varies)              | E3   | Atlantic and ancient slavery; abolition: Britain 1833, US 1865, Brazil 1888 |
| LB6  | Guild monopoly and corporate privilege          | Towns                                  | Col +.10, Mkt −.10                  | E2   | European craft guilds                                                       |
| LB7  | Free contract labor                             | Courts, labor market                   | Mkt +.15, Pri +.05                  | E2   | Nineteenth-century liberal labor law                                        |
| LB8  | Labor protections and union rights              | Industrial                             | s +.10, Red +.05, Col +.05          | E3   | Factory Acts (UK, from 1833); wage bargaining                               |
| LB9  | Labor direction and assignment                  | Central planning, wartime              | d +.15, Red +.10                    | E3   | Soviet restrictions on changing jobs (1940)                                 |
| LB10 | Codetermination and self-management             | Industrial                             | Col +.15, s +.10                    | E2   | German _Mitbestimmung_ (from 1951)                                          |
| LB11 | Basic income or job guarantee                   | High fiscal capacity                   | Red +.10, Per +.05                  | E3   | Alaska Permanent Fund Dividend (since 1982), public work guarantees         |
| LB12 | AI-labor taxation and transition rules          | Automation era                         | Red +.10, Col +.05                  | E4   | Speculative                                                                 |

**LB5 content policy.** Slavery appears as a historical clause under the plantation and slave-trade economies. It raises short-run output for owners but, in the simulation, produces convex costs: resistance and flight rise with coercion, mortality and demographic damage appear in the population ledger, legitimacy among the enslaved and abolitionists falls, and the clause generates abolition dynamics (international pressure, internal revolt, economic obsolescence). The player does not see it as a "+X% production" modifier. The enslaved are populations with interests, not an input.

### 4.3 Family and kinship (FM)

| ID   | Clause option                                         | Prerequisite / era      | R\* effect                   | Enf. | Analogue                                                               |
| ---- | ----------------------------------------------------- | ----------------------- | ---------------------------- | ---- | ---------------------------------------------------------------------- |
| FM1  | Clan exogamy and marriage alliance by custom          | Any                     | Rec +.10, Tra +.10           | E0   | Kinship systems; alliance theory                                       |
| FM2  | Bridewealth or dowry regime                           | Pastoral/agrarian       | Rec +.05, Pri +.05           | E1   | Bridewealth in many African societies; European dowries                |
| FM3  | Polygyny permitted or banned                          | Any                     | d ± .05; inequality dynamics | E1   | Henrich, Boyd & Richerson (2012) on monogamous marriage                |
| FM4  | Collective kin liability                              | Weak state              | Rec +.10, i-load −           | E1   | Clan responsibility, wergild networks                                  |
| FM5  | Church-regulated marriage (cousin bans, monogamy)     | Established church      | Tra +.10, Pri +.05           | E2   | Medieval Western Church; Henrich (2020) on kin-network erosion         |
| FM6  | Civil registration of births, marriages and deaths    | Writing, administration | LR +.10, i requirement       | E3   | Parish registers; Napoleonic civil status; permanent surnames          |
| FM7  | Women's property rights and legal capacity            | Courts                  | Pri +.05, s +.05             | E2   | Married Women's Property Acts (UK, 1870 and 1882)                      |
| FM8  | Divorce and family courts                             | Courts                  | LR +.05, Tra −.05            | E2   | Modern family law                                                      |
| FM9  | Pronatalist or limiting population policy             | Census, administration  | d +.10; demographic effects  | E3   | Allowances and incentives; coercive programs carry visible human costs |
| FM10 | Kinship rules for reproductive technology and uploads | Future                  | LR +.05                      | E4   | Speculative                                                            |

### 4.4 Succession (SC)

Succession covers both the transfer of office and the transmission of property. Rules for office succession are central to stability: primogeniture is associated with longer survival of European monarchies than unstable alternatives (Kokkonen & Sundell, 2014).

| ID   | Clause option                                                | Prerequisite / era   | R\* effect                    | Enf. | Analogue                                          |
| ---- | ------------------------------------------------------------ | -------------------- | ----------------------------- | ---- | ------------------------------------------------- |
| SC1  | Consensus choice of leader                                   | Band                 | Rec +.05, s +.10              | E0   | Egalitarian bands                                 |
| SC2  | Achievement-based big-man competition                        | Chiefdom             | Cha +.15                      | E0   | Melanesian big-men                                |
| SC3  | Lateral succession among capable kin                         | Early polities       | Tra +.10, instability +       | E1   | Tanistry; Ottoman princely competition            |
| SC4  | Agnatic primogeniture                                        | Dynasty              | Tra +.15                      | E1   | Capetian France; Salic rule                       |
| SC5  | Partible inheritance and appanages                           | Dynasty, nomadic     | Fragmentation risk +          | E1   | Frankish partitions; Mongol appanages             |
| SC6  | Designation with council confirmation                        | Courts, councils     | Tra +.05, LR +.05             | E2   | Roman adoptive succession                         |
| SC7  | Election by electors                                         | Estates              | LR +.10, s +.05               | E2   | Holy Roman Empire (Golden Bull, 1356)             |
| SC8  | Merit selection by examination                               | Literate bureaucracy | LR +.15, Per +.10             | E3   | Chinese examinations (abolished 1905)             |
| SC9  | Popular election with term limits                            | Representative state | LR +.20, s +.10               | E3   | Modern republics                                  |
| SC10 | Party or politburo selection                                 | Party-state          | Cha +.10, d +.05              | E2   | Single-party systems                              |
| SC11 | Sortition among qualified candidates, algorithmic assignment | Future               | LR +.10                       | E4   | Speculative (Athenian lot as precedent)           |
| SC12 | Testamentary freedom vs forced heirship; estate taxes        | Courts               | Pri ± .05, Red + (estate tax) | E3   | Roman and civil-law heirship; modern estate taxes |

### 4.5 Religion (RL)

See [CultureAndReligion.md](./CultureAndReligion.md) for religious dynamics; this table covers legal status.

| ID   | Clause option                                       | Prerequisite / era      | R\* effect         | Enf. | Analogue                                              |
| ---- | --------------------------------------------------- | ----------------------- | ------------------ | ---- | ----------------------------------------------------- |
| RL1  | Animist custom and ritual specialists, no church    | Any                     | Tra +.10           | E0   | Foragers and early agrarians                          |
| RL2  | Sacral kingship                                     | Early state             | Tra +.15, d +.10   | E1   | Egypt; Japan                                          |
| RL3  | State cult and civic ritual                         | State                   | Tra +.10, LR +.05  | E2   | Roman civic religion                                  |
| RL4  | Established church with tithe and clerical courts   | Church organization     | Tra +.15, Sta +.10 | E3   | Medieval Latin Church                                 |
| RL5  | Tolerance with differentiated status                | Multi-faith empire      | s +.05, LR +.05    | E2   | Dhimma arrangements, later millet system              |
| RL6  | Confessional territorial rule                       | Reformation era         | Tra +.10, d +.05   | E2   | Peace of Augsburg (1555): _cuius regio, eius religio_ |
| RL7  | Freedom of worship and disestablishment             | Pluralism, courts       | s +.10, LR +.10    | E2   | US First Amendment (1791)                             |
| RL8  | Strict secularism                                   | Modern state            | LR +.15, Tra −.15  | E3   | French separation law (1905)                          |
| RL9  | Religious law as a source of civil law              | Jurists                 | Tra +.15           | E3   | Canon law; _fiqh_-based courts                        |
| RL10 | State atheism and anti-religious campaigns          | Party-state             | d +.10, Tra −.15   | E4   | Consequences shown: underground practice, backlash    |
| RL11 | Licensing of books, doctrine-constrained technology | Printing, strong church | Tra +.10, d +.05   | E3   | Index of Prohibited Books (1559)                      |

### 4.6 Trade and foreign exchange (TR)

Clauses here select which exchange protocols a polity can speak ([InterRegimeExchange.md](./InterRegimeExchange.md)) and the gateways that quarantine them.

| ID   | Clause option                                       | Prerequisite / era     | R\* effect         | Enf. | Protocol link                                                  |
| ---- | --------------------------------------------------- | ---------------------- | ------------------ | ---- | -------------------------------------------------------------- |
| TR1  | Gift and ritual exchange only                       | Any                    | Rec +.10           | E0   | Gift                                                           |
| TR2  | Border barter and silent trade allowed              | Any                    | Mkt +.02           | E1   | Silent trade                                                   |
| TR3  | Tribute-and-investiture system                      | Tributary state        | Red +.05           | E2   | Tribute                                                        |
| TR4  | Designated ports of trade                           | Administration         | Red +.05, Mkt +.05 | E2   | Port of trade (Dejima, Canton)                                 |
| TR5  | Chartered monopolies                                | Mercantile state       | Mkt +.05, Sta +.05 | E2   | Chartered company                                              |
| TR6  | Navigation acts and mercantile tariffs              | Fiscal-military state  | Red +.05, d +.05   | E3   | English Navigation Acts (1651)                                 |
| TR7  | Free trade                                          | Strong market sector   | Mkt +.15, Red −.10 | E2   | Market; Corn Law repeal (1846); Cobden–Chevalier treaty (1860) |
| TR8  | Infant-industry protection and managed trade        | Developmental capacity | Red +.05, Mkt +.05 | E3   | Developmental states                                           |
| TR9  | State trading monopoly with plan-based import lists | Central planning       | Red +.15, Sta +.10 | E3   | Clearing; Soviet foreign-trade monopoly (1918)                 |
| TR10 | Capital controls and currency convertibility        | Banking system         | Red ± .05          | E3   | Bretton Woods era                                              |
| TR11 | Special economic zone statutes                      | Central authority      | Mkt +.10 (zone)    | E2   | SEZ (Shenzhen, 1980)                                           |
| TR12 | Embargo, sanctions and export controls              | Strong navy or finance | d +.05             | E3   | Hirschman (1945) leverage                                      |
| TR13 | Interplanetary customs and light-lag clearing rules | Space era              | Mkt ± .05          | E3   | Interstellar delayed trade                                     |

### 4.7 Citizenship and migration (CZ)

| ID   | Clause option                                     | Prerequisite / era   | R\* effect                   | Enf. | Analogue                                             |
| ---- | ------------------------------------------------- | -------------------- | ---------------------------- | ---- | ---------------------------------------------------- |
| CZ1  | Membership by kinship and ritual adoption         | Band, chiefdom       | Rec +.10                     | E0   | Adoption and marriage incorporate outsiders          |
| CZ2  | Subject by oath of allegiance                     | Feudal               | Tra +.10                     | E1   | Feudal homage                                        |
| CZ3  | Citizen / resident foreigner / slave distinction  | City-state           | s +.05 (citizens), exclusion | E2   | Athens (citizenship law of 451 BCE); Rome            |
| CZ4  | Legal orders (clergy, nobility, commoners)        | Estates              | Tra +.10, s ± .05            | E2   | Estates of the realm                                 |
| CZ5  | Nationality code (descent or birthplace)          | Registration         | LR +.10                      | E3   | French nationality law (1889), German law (1913)     |
| CZ6  | Passport and border-control regime                | Mass records         | d +.05, i requirement        | E3   | Torpey (2000)                                        |
| CZ7  | Internal residence control                        | Registration, party  | d +.10                       | E3   | Hukou (China, 1958); Soviet _propiska_               |
| CZ8  | Immigration quotas and guest-worker schemes       | Industrial           | Mkt +.05                     | E3   | US Bracero (1942–64); German guest workers (1955–73) |
| CZ9  | Refugee protection                                | International order  | LR +.05                      | E3   | 1951 Refugee Convention                              |
| CZ10 | Exit rights vs exit bans                          | Border control       | s ± .10, d ± .10             | E3   | Emigration restrictions in closed regimes            |
| CZ11 | Habitat and colony citizenship; digital residency | Space or digital era | LR +.05                      | E3   | Estonian e-Residency (2014) as precursor             |

### 4.8 Justice and punishment (JU)

| ID   | Clause option                                            | Prerequisite / era     | R\* effect         | Enf. | Analogue                                                                    |
| ---- | -------------------------------------------------------- | ---------------------- | ------------------ | ---- | --------------------------------------------------------------------------- |
| JU1  | Compensation and feud settlement with mediators          | Any                    | Rec +.05, Tra +.10 | E1   | Wergild; blood-price systems                                                |
| JU2  | Community council, shaming and ostracism                 | Band, village          | s +.05             | E0   | Leveling mechanisms (Boehm, 1999)                                           |
| JU3  | Ordeal and oath-helping                                  | Pre-court              | Tra +.10           | E1   | Medieval compurgation and ordeals                                           |
| JU4  | Discretionary ruler's justice                            | Early state            | d +.10             | E2   | Kadi justice (Weber, 1922)                                                  |
| JU5  | Royal courts and writ procedure                          | Feudal, state          | LR +.10, d −.05    | E2   | English common-law development                                              |
| JU6  | Codified penal code with graded penalties                | Writing, codification  | LR +.15            | E3   | Tang Code; Beccaria (1764) reforms                                          |
| JU7  | Inquisitorial procedure                                  | Professional judiciary | LR +.05, d +.05    | E3   | Continental procedure                                                       |
| JU8  | Adversarial trial, jury, rights of the accused           | Independent courts     | s +.10, LR +.10    | E3   | Habeas Corpus Act (1679)                                                    |
| JU9  | Imprisonment and penitentiaries                          | Fiscal capacity        | d +.05             | E3   | Nineteenth-century penitentiaries                                           |
| JU10 | Capital and corporal punishment regimes (retain/abolish) | Any                    | d ± .05            | E2   | Varies                                                                      |
| JU11 | Administrative detention and special tribunals           | Party-state            | d +.15, s −.10     | E3   | Content policy: shown as consequences (fear, hidden dissent, loss of trust) |
| JU12 | Restorative justice programs                             | Courts                 | Rec +.05, LR +.05  | E2   | Modern restorative programs                                                 |
| JU13 | Algorithmic policing and AI adjudication                 | AI era                 | LR +.10, d +.05    | E4   | Speculative; see AI domain (§4.15)                                          |

### 4.9 Governance and procedure (GV)

This domain is the **meta-law**: it defines who may change the other clauses (§9) and shields some of them (§10).

| ID   | Clause option                                        | Prerequisite / era   | R\* effect                  | Enf. | Analogue                                 |
| ---- | ---------------------------------------------------- | -------------------- | --------------------------- | ---- | ---------------------------------------- |
| GV1  | Consensus council                                    | Band                 | s +.15, Rec +.05            | E0   | Egalitarian decision making              |
| GV2  | Council of elders or chiefly council                 | Chiefdom             | Tra +.10                    | E1   | Elders' councils                         |
| GV3  | Hereditary decree with advisory council              | Early state, empire  | d +.20                      | E2   | Imperial courts                          |
| GV4  | Assembly of vassals or estates                       | Feudal               | s +.10, Tra +.05            | E2   | Curia regis; Cortes; Estates-General     |
| GV5  | Citizen assembly (direct, with or without sortition) | City-state           | s +.15, LR +.10             | E2   | Athenian assembly; Ober (2008)           |
| GV6  | Representative parliament with defined franchise     | Representative state | s +.20, LR +.15             | E3   | UK Reform Acts (1832, 1867, 1918, 1928)  |
| GV7  | Party-state organs (congress, central committee)     | Party-state          | d +.20, Cha +.10            | E3   | Leninist systems                         |
| GV8  | Referendum and popular initiative                    | Literate electorate  | s +.10, LR +.10             | E3   | Swiss popular initiative (federal, 1891) |
| GV9  | Independent agencies (central bank, regulators)      | Professional state   | LR +.10, d −.05             | E3   | Independent central banks                |
| GV10 | Federalism and regional autonomy                     | Large territory      | s +.10, d −.10              | E3   | Federal systems                          |
| GV11 | Emergency powers and martial law                     | Any state            | d +.15, s −.10 while active | E2   | Constitutional emergency clauses         |
| GV12 | Term limits and office rotation                      | Representative state | s +.05                      | E3   | Modern constitutions                     |
| GV13 | Deliberative assemblies with AI-assisted drafting    | Future               | s +.10, LR +.10             | E4   | Speculative                              |

### 4.10 Military obligation (ML)

| ID   | Clause option                                    | Prerequisite / era        | R\* effect       | Enf. | Analogue                                             |
| ---- | ------------------------------------------------ | ------------------------- | ---------------- | ---- | ---------------------------------------------------- |
| ML1  | Voluntary war-band following a leader            | Any                       | Cha +.10         | E0   | Raiding parties                                      |
| ML2  | Universal participation of adult males by custom | Band, tribe               | s +.05           | E1   | Tribal militias                                      |
| ML3  | Feudal service (limited days, by tenure)         | Feudal                    | Tra +.10         | E1   | Knight service                                       |
| ML4  | Mercenary contracts                              | Money economy             | Mkt +.05         | E2   | Condottieri; Swiss mercenaries                       |
| ML5  | Standing army paid by taxes                      | Fiscal-military state     | d +.10, Red +.05 | E3   | Early modern standing armies                         |
| ML6  | Mass conscription                                | Registration, nationalism | d +.10, Per +.05 | E3   | _Levée en masse_ (1793); Prussian reforms            |
| ML7  | Professional volunteer force                     | Rich economy              | Mkt +.05         | E3   | US all-volunteer force (1973)                        |
| ML8  | Citizen militia                                  | Strong society            | s +.10           | E2   | Swiss militia; urban militias                        |
| ML9  | Ban on private armies (monopoly on violence)     | Strong state              | d +.10, Sta +.05 | E3   | Tilly (1990); Weber (1922)                           |
| ML10 | Recognition of conscientious objection           | Rights culture            | s +.05, LR +.05  | E3   | Modern alternative-service laws                      |
| ML11 | Limits on autonomous weapons and AI command      | AI era                    | LR +.05          | E4   | Speculative                                          |
| ML12 | Space weapons restrictions                       | Space era                 | LR +.05          | E3   | Outer Space Treaty (1967), art. IV (no WMD in orbit) |

### 4.11 Money and banking (MB)

| ID   | Clause option                                    | Prerequisite / era     | R\* effect              | Enf. | Analogue                                                  |
| ---- | ------------------------------------------------ | ---------------------- | ----------------------- | ---- | --------------------------------------------------------- |
| MB1  | No money; obligation ledgers and gifts           | Any                    | Rec +.10                | E0   | Gift economies                                            |
| MB2  | Commodity money                                  | Trade networks         | Mkt +.05                | E1   | Shells, salt, silver                                      |
| MB3  | State coinage with seigniorage and debasement    | Mint, metals           | Red +.05, d +.05        | E3   | Roman debasement                                          |
| MB4  | Temple or palace accounting units, rations       | Early state            | Red +.10                | E2   | Mesopotamian silver and barley accounts                   |
| MB5  | Private credit instruments and bills of exchange | Merchant courts        | Mkt +.10                | E2   | Medieval bills of exchange                                |
| MB6  | Usury ban and interest ceilings                  | Religious or political | Tra +.05, Mkt −.05      | E2   | Canon-law usury ban; circumvention is typical (§11)       |
| MB7  | Chartered public bank or central bank            | Fiscal state           | LR +.10, Mkt +.05       | E3   | Riksbank (1668), Bank of England (1694)                   |
| MB8  | Gold standard                                    | Trade integration      | Mkt +.10, d −.05        | E3   | Classical gold standard (c. 1870–1914; Eichengreen, 1992) |
| MB9  | Fiat money with independent central bank         | Modern state           | LR +.10                 | E3   | Post-1971 regimes                                         |
| MB10 | Bank regulation and deposit insurance            | Banking sector         | Red +.05, LR +.05       | E3   | FDIC (1933)                                               |
| MB11 | Dual-circuit money (cash and non-cash)           | Central planning       | Red +.15                | E3   | Soviet-type systems                                       |
| MB12 | State-directed credit allocation                 | Developmental capacity | Red +.10, Sta +.05      | E3   | Developmental states                                      |
| MB13 | Digital currency and programmable money          | Digital era            | Red +.05; i requirement | E4   | Central bank digital currencies                           |
| MB14 | Reputation-based accounting without interest     | Commons                | Rec +.15                | E4   | Speculative                                               |

### 4.12 Information and press (IN)

| ID   | Clause option                                         | Prerequisite / era | R\* effect             | Enf. | Analogue                                  |
| ---- | ----------------------------------------------------- | ------------------ | ---------------------- | ---- | ----------------------------------------- |
| IN1  | Gossip norms and ritual secrecy                       | Any                | Tra +.10               | E0   | Initiation-based knowledge                |
| IN2  | Scribal or priestly monopoly on writing               | Early state        | d +.10, Tra +.05       | E1   | Early literacy                            |
| IN3  | Licensing and prior censorship of print               | Printing           | d +.10                 | E3   | English Licensing Act (1662, lapsed 1695) |
| IN4  | Free press and libel law                              | Independent courts | s +.15                 | E3   | US First Amendment (1791)                 |
| IN5  | State media monopoly                                  | Party-state        | d +.15, Cha +.10       | E3   | Propaganda systems                        |
| IN6  | Mandatory statistics, census and enterprise reporting | Administration     | i requirement; LR +.05 | E3   | Census acts; planning reports             |
| IN7  | Official secrets and surveillance statutes            | Modern state       | d +.10                 | E3   | Security laws                             |
| IN8  | Freedom of information and open data                  | Free press, courts | s +.10, LR +.10        | E3   | Sweden's Freedom of the Press Act (1766)  |
| IN9  | Data protection and privacy                           | Digital era        | s +.05, LR +.05        | E4   | GDPR (2018)                               |
| IN10 | Algorithmic transparency and AI-content labeling      | AI era             | s +.05                 | E4   | Emerging regulation                       |
| IN11 | Telemetry mandates for real-time planning             | Cybernetic         | d +.10, i requirement  | E4   | Speculative                               |

IN6 is special: it **sets the InfoMode** the player has ([ArchetypeCatalog.md](./ArchetypeCatalog.md) §4). A tributary state that never writes a census clause stays blind; a planning state that mandates enterprise reporting gets `PlanReport` with its bias.

### 4.13 Environment (EN)

| ID   | Clause option                                | Prerequisite / era  | R\* effect         | Enf. | Analogue                                        |
| ---- | -------------------------------------------- | ------------------- | ------------------ | ---- | ----------------------------------------------- |
| EN1  | Taboos and customary seasonal closures       | Any                 | Com +.05, Tra +.05 | E0   | Sacred groves; seasonal bans                    |
| EN2  | Royal forests and game laws                  | State               | Sta +.05, d +.05   | E2   | Forest law; Charter of the Forest (1217)        |
| EN3  | Water rights (riparian, prior appropriation) | Courts              | Pri +.05           | E2   | Western water law                               |
| EN4  | Common-pool quotas (fisheries, grazing)      | Monitoring          | Com +.10           | E2   | Ostrom (1990) design principles                 |
| EN5  | Pollution standards and liability            | Industrial          | Red +.05           | E3   | Alkali Act (UK, 1863); Clean Air Act (UK, 1956) |
| EN6  | Environmental assessment and review          | Professional state  | LR +.05            | E3   | NEPA (US, 1969)                                 |
| EN7  | Carbon pricing and cap-and-trade             | Monitoring, markets | Mkt +.05           | E4   | EU ETS (2005)                                   |
| EN8  | Protected areas and rights of nature         | Modern              | Com +.05           | E3   | National parks; Te Awa Tupua Act (2017)         |
| EN9  | Planetary protection and terraforming rules  | Space era           | LR +.05            | E4   | OST art. IX; COSPAR guidelines                  |
| EN10 | Geoengineering governance                    | Advanced            | d +.05             | E4   | Emerging debate                                 |

### 4.14 Space and commons (SP)

| ID   | Clause option                                           | Prerequisite / era | R\* effect         | Enf. | Analogue                                                                     |
| ---- | ------------------------------------------------------- | ------------------ | ------------------ | ---- | ---------------------------------------------------------------------------- |
| SP1  | Non-appropriation of celestial bodies                   | Treaty-making      | Com +.10           | E3   | Outer Space Treaty (1967), art. II                                           |
| SP2  | Common heritage of mankind regime                       | Multilateral       | Com +.20, Sta +.05 | E4   | Moon Agreement (1979), art. 11; few parties                                  |
| SP3  | Licensed use rights and ownership of extracted material | Commercial space   | Pri +.10           | E3   | US Commercial Space Launch Competitiveness Act (2015); Luxembourg law (2017) |
| SP4  | Safety zones and deconfliction                          | Multiple actors    | LR +.05            | E3   | Artemis Accords (2020)                                                       |
| SP5  | Registry jurisdiction over objects and habitats         | Registry           | Sta +.05           | E3   | OST art. VIII; Registration Convention (1975)                                |
| SP6  | Claim by use and settlement                             | Frontier           | Pri +.15           | E4   | Lockean frontier; contested under SP1                                        |
| SP7  | Orbital slot and spectrum allocation                    | Crowded orbit      | Red +.05           | E3   | ITU allocation                                                               |
| SP8  | Colony self-governance charters                         | Light-lag          | s +.10             | E3   | See §13                                                                      |
| SP9  | Interstellar right-of-way and arrival conventions       | Interstellar       | LR +.05            | E4   | Speculative                                                                  |
| SP10 | Biosphere quarantine laws                               | Space era          | d +.05             | E4   | Planetary protection                                                         |

### 4.15 AI and personhood (AI) — future

| ID  | Clause option                                      | Prerequisite / era | R\* effect | Enf. | Analogue                                                                                |
| --- | -------------------------------------------------- | ------------------ | ---------- | ---- | --------------------------------------------------------------------------------------- |
| AI1 | AI as a tool; owner liable                         | AI era             | Pri +.05   | E3   | Product liability analogues                                                             |
| AI2 | Operator and developer duty of care                | AI era             | LR +.05    | E3   | Safety regulation                                                                       |
| AI3 | Mandatory audit and explainability                 | Audit capacity     | LR +.10    | E4   | EU AI Act (2024)                                                                        |
| AI4 | Limited legal agency (purpose-limited entity)      | AI era             | Mkt +.05   | E4   | "Electronic person" proposal (EP, 2017); Solum (1992); Bryson, Diamantis & Grant (2017) |
| AI5 | Value charters binding AI stewards                 | Governing AI       | LR +.10    | E4   | See [ArtificialIntelligence.md](./ArtificialIntelligence.md)                            |
| AI6 | Functional legal personhood (like firms or rivers) | Advanced AI        | Col +.05   | E4   | Stone (1972); Te Awa Tupua Act (2017)                                                   |
| AI7 | Rights of digital minds and uploads                | Speculative        | s +.10     | E4   | Speculative                                                                             |
| AI8 | Capability caps and licensing of frontier systems  | Advanced AI        | d +.10     | E4   | Emerging regulation                                                                     |
| AI9 | Human-in-the-loop for coercive decisions           | AI era             | s +.05     | E3   | Due-process rules                                                                       |

## 5. From Clauses to the De Jure Regime Target

### 5.1 Options

| Option | Description                                                                                                     | Pros                                                                 | Cons                                                                        |
| ------ | --------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------- | --------------------------------------------------------------------------- |
| A      | The regime vector is read directly from the laws (laws _are_ the regime)                                        | Simple                                                               | Ignores de facto power; contradicts [RegimeSystem.md](./RegimeSystem.md) §2 |
| **B**  | Laws set a **target** `R*`; the de facto vector `R` moves toward it at a rate set by enforcement and compliance | Captures the de jure / de facto gap; consistent with existing design | Needs calibration of rates                                                  |
| C      | Laws only change behavior of agents; the regime vector is purely emergent                                       | Most realistic in principle                                          | Weak identity; hard to guarantee distinct lenses; hard to explain           |

**Recommendation: B**, as in [CoreSimulation.md](./CoreSimulation.md) §5.

### 5.2 Formulas

```
R*  = Π( B(t) + Σ_c  θ_c · reach_c · M_c )
dR/dt = ρ_g · κ̄_g · (R* − R)  +  C_exchange  +  shocks  +  ε
```

- `B(t)` is the **structural baseline** implied by technology, ecology and demography (e.g. storable surplus and circumscription raise the feasible inequality; computing raises the feasible planning capacity). Laws push `R*` around `B`; they cannot place a society outside what its material base supports for long.
- `M_c` is the clause effect vector (the "R\* effect" column in §4); `reach_c` is the share of population or assets covered; `Π` projects the simplex components onto their simplexes and clamps the others.
- `ρ_g` is the speed at which each component group moves when the law is fully obeyed. Illustrative per-year values: allocation 0.08, ownership 0.03, despotic power 0.10, society power 0.05, legitimacy composition 0.05. Infrastructural power `i` is **excluded**: it moves only through investment and attention (it takes decades to build records, roads and a trained administration).
- `κ̄_g` is the compliance averaged over clauses that touch component group _g_ (§6.1).
- `C_exchange` is the contamination term from [InterRegimeExchange.md](./InterRegimeExchange.md) §4. It moves `R` but not `R*`, so exchange widens or narrows the gap (§6.3).

**Example (illustrative).** A land reform introduces PR6 (private freehold) at `θ = 0.8`, reach 0.6. `Δ R*_Pri = 0.25 × 0.8 × 0.6 = +0.12`. In a polity with `κ̄_o = 0.5`, `R_Pri` moves `0.03 × 0.5 × 0.12 ≈ +0.002` per year toward target — a slow change that takes decades to close, unless enforcement (registry, courts) is built. This matches the historical slowness of ownership change when the state cannot enforce title.

## 6. Enforcement, Compliance and Tension

### 6.1 Enforcement cost and infrastructural power

Every clause belongs to an **enforcement class** that states how much infrastructural power `i` it presumes (Mann, 1984).

| Class | Meaning                                                       | `i_req` | Cost per affected person (relative) | Typical examples                                       |
| ----- | ------------------------------------------------------------- | ------- | ----------------------------------- | ------------------------------------------------------ |
| E0    | Self-enforcing by custom and reciprocity                      | 0.00    | 0                                   | Sharing norms; taboos                                  |
| E1    | Peer or kin enforcement                                       | 0.05    | 0.05                                | Feud settlement; fief obligations                      |
| E2    | Officials with local knowledge                                | 0.25    | 0.25                                | Corvée; royal courts; tithes                           |
| E3    | Records, registries, regular inspection and a trained service | 0.50    | 0.60                                | Cadasters; income tax; conscription; labor codes       |
| E4    | Pervasive monitoring or digital identity and data systems     | 0.80    | 1.20                                | Data protection; algorithmic rules; programmable money |

Enforcement cost per tick for clause _c_:

```
E_c = e_class(c) · θ_c · N_c / q_agency · (1 − S_l)^φ
```

`N_c` is the number of persons or assets in scope, `q_agency` the productivity of the enforcing organ (from `S_a`, [ArchetypeCatalog.md](./ArchetypeCatalog.md) §2), and `(1 − S_l)^φ` reflects that quasi-voluntary compliance lowers the need for coercion (Levi, 1988). Costs are paid from `S_f` (money, grain) and `S_a` (officials' attention).

**Detection and compliance.** Group _g_ complies with clause _c_ if its gain from violation is below the expected sanction plus the moral cost of violating. With gains distributed across the group (`G ~ N(μ_G, σ_G)`), the compliant share is:

```
κ_{g,c} = Φ( ( p_det · F_c + n_{g,c} − μ_G ) / σ_G )
p_det   = a_c · min(1, i_eff / i_req(c))²
n_{g,c} = ν · fairness_{g,c} · S_l
```

`F_c` is the penalty, `a_c` the attention the agency devotes to the clause, `i_eff` the infrastructural power available in the region (distance and delay decay it), and `n` the norm term. The deterrence structure follows Becker (1968); the squared term makes enforcement collapse quickly when a clause outruns the state's capacity. **Example:** an income-tax clause (E3, `i_req = 0.5`) in a state with `i_eff = 0.4`, attention `a = 0.8`: `p_det = 0.8 × 0.64 ≈ 0.51`. With `F = 2` times the tax and `μ_G = 1.2`, `σ_G = 1`, `n = 0.2`: `κ = Φ((1.02 + 0.2 − 1.2)/1) ≈ Φ(0.02) ≈ 0.51`: only half of liable incomes are declared. The player sees this as the _compliance_ gauge of the clause, never as a hidden roll.

### 6.2 De facto compliance by power holders

Power holders are both the authors and the subjects of the law. Three mechanisms keep or break this link.

1. **Constraints on the sovereign.** The ruler's own compliance with clause _c_ is `κ_sov,c = Φ(λ · (Sanction_sov − Gain_sov))`, where `Sanction_sov = w_J·J + w_s·s + w_v·V + w_k·K_stake` combines court independence `J` (§7), society power `s`, the strength of veto players `V` and stakes in credible commitment `K_stake` (e.g. lenders' reaction). This is the mechanism behind North & Weingast (1989): constitutional constraints raise the ruler's credibility and so borrowing capacity (`S_k`).
2. **Exemptions that emerge.** If a powerful group's compliance is below a threshold the system records a **de facto exemption** (benefit of clergy, noble tax privileges). The burden shifts to others (tax incidence), reducing perceived fairness for the rest and lowering their compliance (`fairness` in §6.1).
3. **Agents with interests.** Enforcers are principals' agents with their own incentives (private trade, bribery, collusion). The quality factor `q_o` falls under capture; the effect is stronger under long delay (company-state, empires). In the rule-by-law model of authoritarian regimes (Ginsburg & Moustafa, 2008), the courts are used to monitor agents and to bind the ruler _in narrow domains_ (commercial law) so that investors trust it, while remaining subordinate in political cases.

### 6.3 Legitimacy tension

The **tension** `T` is the gap between the laws and practice **and** between the laws and the population's norms (Kuran, 1995 on hidden preferences):

```
T = Σ_c ω_c · θ_c · [ α·(1 − κ̄_c)  +  β·|θ_c − ν_c|  +  γ·x_c ]
```

- `κ̄_c` is the clause's average compliance (§6.1).
- `ν_c` is the population's customary norm on the clause's dimension (§8); `|θ_c − ν_c|` is the norm gap.
- `x_c` is the **unequal exemption index**, the inequality of compliance across groups (§6.2).
- `ω_c` weights clauses by salience (religion, property, justice and military obligation outweigh minor rules). Illustrative `α = 1.0, β = 0.8, γ = 0.5`.

**Example.** A conscription clause (ML6) at `θ = 0.8`, with `κ̄ = 0.6`, norm `ν = 0.3` and exemption index `x = 0.2` (wealthy buy substitutes), `ω = 0.9`: `T_c = 0.9 × 0.8 × [0.4 + 0.8 × 0.5 + 0.5 × 0.2] = 0.72 × 0.9 ≈ 0.65`. High tension: draft riots, evasion, and an erosion of `S_l` in affected regions.

Effects of `T`:

| Effect                             | Mechanism                                                                                                                                             |
| ---------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| Loss of quasi-voluntary compliance | `dS_l/dt −= λ_T · T`; the damage spills over to other clauses (erosion of the rule of law)                                                            |
| Black and grey markets             | A smuggling channel opens in the relevant domain at a rate proportional to `T_trade, T_property` ([InterRegimeExchange.md](./InterRegimeExchange.md)) |
| Corruption                         | `q_o` falls in agencies responsible for clauses with high `T` (enforcers sell exemptions)                                                             |
| Hidden dissent                     | Public dissent understates private dissent (preference falsification); visible triggers can cause a sudden cascade (Kuran, 1995)                      |
| Reform pressure                    | Reform proposals appear in the player's agenda; opposition groups use `T` as their narrative; crises raise their weight (RegimeSystem §7)             |

Law that is **ahead** of norms (prohibitions without support) generates evasion; law that is **behind** norms (obsolete restrictions) generates informal practice that later forces a de jure change. Both are legitimate historical patterns. Exchange contamination (`C_exchange`) raises `T` when it moves `R` away from `R*`: opening a planned economy by SEZ widens the gap in the planning clauses, which is why liberalizing states often rewrite law afterwards.

What the player sees depends on the lens: a band feels tension as mood at the fire; a tributary emperor sees memorials and flight from the registers; a liberal parliament sees polls and shadow-economy estimates; a planning state sees reported compliance and must infer the rest (see §14).

## 7. Courts and Judicial Review

Courts are agents of enforcement and dispute resolution. A polity's court system has parameters:

| Parameter                 | Meaning                                                                 |
| ------------------------- | ----------------------------------------------------------------------- |
| `J` independence (0..1)   | Ability to decide against the ruler or the powerful without retaliation |
| `P` professionalization   | Training and procedural consistency; lowers variance and corruption     |
| `C` coverage and capacity | Share of disputes that reach a court; backlog and delay                 |
| `B` bias                  | Systematic tilt by class, faith or faction                              |

Dispute flow: `D = pop × density × clause_volume`; capacity `Q ∝ judges × P`; backlog grows when `D > Q`, which raises `1 − κ` in all clauses that rely on courts. Courts also contribute to credible commitment: reliable enforcement of contracts feeds `S_k` (Greif, 2006; North, 1990).

### 7.1 Court types

| Type                                   | Era / regime                      | Typical `J`, `P`       | Notes                                                                                         |
| -------------------------------------- | --------------------------------- | ---------------------- | --------------------------------------------------------------------------------------------- |
| Community moot / council               | Band, chiefdom                    | `J` n/a, `P` low       | Mediation; ostracism is the sanction                                                          |
| Ruler's justice (kadi-type discretion) | Early state, tributary            | `J` low, `P` low       | Fast and flexible; unpredictable (Weber, 1922)                                                |
| Royal courts with writs                | Feudal, mercantile                | `J` medium, `P` medium | Competes with seigneurial and church courts; jurisdiction conflict is a gameplay driver       |
| Church courts                          | Theocracy, medieval               | `J` medium, `P` high   | Own law (canon law); sanctions include excommunication                                        |
| Merchant courts                        | City-states, mercantile           | `J` medium, `P` medium | Fast contract resolution; reputational enforcement (Greif, 1993)                              |
| Independent judiciary                  | Liberal, CME                      | `J` high, `P` high     | Can strike down statutes where the constitution allows (Shapiro, 1981; Landes & Posner, 1975) |
| Constitutional court                   | Modern constitutional democracies | `J` high               | Specialized review of laws                                                                    |
| Party-controlled courts                | Party-state, planning             | `J` low, `P` medium    | Rule by law; commercial courts may be partially insulated (Ginsburg & Moustafa, 2008)         |
| Algorithmic adjudication               | Algorithmic technocracy, commons  | `J` design-dependent   | Consistent but opaque; appeal to humans is a clause (AI3, AI9)                                |

### 7.2 Judicial review

A statute `c` challenged before a court with review power is struck down with probability

```
P_strike = J · conflict_c · (1 − R_curb)
```

where `conflict_c ∈ [0,1]` measures conflict with a shielded clause or a rights clause, and `R_curb` is the risk of retaliation (court-packing, defiance, jurisdiction stripping), which grows with the ruler's despotic power `d` and with the ruler's incentive to defy. When a law is struck down, the ruler can **comply** (coalition cost `S_c`), **defy** (loss of `S_k` and `S_l`, a constitutional crisis), **amend** (needs the amendment procedure, §10), or **circumvent** (a revised statute, a new loophole). Courts thus create veto points that raise `S_k` at the price of flexibility (Tsebelis, 2002). Where courts have no review power (parliamentary sovereignty, decree states), the player's laws are limited only by compliance and the veto players of §9.

## 8. Customary Law, Written Law and Codification

### 8.1 Customary law

Before writing exists, law is **custom**: a set of norms `ν_c` that the community holds about each clause dimension. Customary clauses (`origin = custom`) are E0/E1: they have little enforcement cost and high legitimacy because `θ_c = ν_c`. They cannot be **enacted**; they drift:

```
dν_c/dt = ρ_ν · (practice_c − ν_c)  +  conformist and prestige bias  +  elite influence
```

with conformist and prestige transmission from [CoreSimulation.md](./CoreSimulation.md) §2 (Boyd & Richerson, 1985) and elite influence that scales with the status of the person adopting the new practice. A band leader who tries to impose a new rule triggers leveling (Boehm, 1999); a chief can change custom faster by feasting and ritual. Customary law persists in every later era alongside written law (village custom, commercial usage, kin obligations) and is the source of the **norm gap** in §6.3 (see Ellickson, 1991 on how groups order disputes without law).

### 8.2 Codification events

When writing and legal specialists exist, a polity can **codify**: write down customs, rulings or decrees. This is a discrete **event** with consequences, not a free upgrade.

| Type                 | Content                                              | Prerequisite                         | Effects                                                                                                                       |
| -------------------- | ---------------------------------------------------- | ------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------- |
| Oral law specialists | Lawspeakers recite rules (no writing)                | Social specialization                | Raises consistency of custom; slow drift                                                                                      |
| Compilation          | Collect precedents and customary rulings into a text | Writing, scribes, a sponsor          | `θ_c` snapshot of `ν_c`; predictability up (`S_k`); enforcement cost down; ossification (`ρ_ν × 0.5`)                         |
| Restatement          | Systematize and edit a compilation with authority    | Jurists, a stable court system       | Resolves contradictions; the sponsor can shift clauses by `≤ δ` in their favor, creating a norm gap in those clauses          |
| Systematic code      | Comprehensive code with general principles           | Professional jurists, strong state   | Large gain in `i`-efficiency (clauses are uniform); reception into new territories; high initial cost and norm gap if foreign |
| Reception            | Import a foreign code                                | Modernizing elite; external pressure | Fast capacity gain, large `                                                                                                   | θ − ν | `for many clauses at once; tension, with elite-driven reform (a temporary spike in`T`) |

Historical anchors for events: the Code of Ur-Nammu (c. 2100 BCE), the Code of Hammurabi (c. 1754 BCE), the Twelve Tables (c. 451–450 BCE), Justinian's Corpus Juris Civilis (529–534 CE), the Tang Code (653 CE, building on an earlier 624 code), Magna Carta (1215), the Napoleonic Code (1804), the Meiji civil codes (1896–98) and the Turkish adoption of a Swiss-derived civil code (1926). Hart (1961) and Fuller (1964) give the conceptual criteria used for "is this a code, and does it function as law?" (generality, promulgation, clarity, consistency, non-retroactivity). Legal tradition matters: legal origins differ in how much they empower judges versus statutes (La Porta et al., 2008); the game treats these as **data-driven tradition tags** that set initial court powers.

**Alternatives for codification mechanics.**

| Option | Description                                               | Pros                                                 | Cons                                    |
| ------ | --------------------------------------------------------- | ---------------------------------------------------- | --------------------------------------- |
| A      | A tech unlocks "written law" with a flat bonus            | Simple                                               | Gamey; contradicts the realism priority |
| **B**  | Codification as a sponsored event with trade-offs (above) | Traceable; historical analogues; interesting choices | Needs event content                     |
| C      | Fully emergent: written law arises from agent behavior    | Maximum realism                                      | Hard to control and explain             |

**Recommendation: B**, with event triggers computed from the simulation (writing, jurists, a stable state), so a codification can emerge _when its conditions hold_ and the player can sponsor or delay it.

## 9. Law-Change Procedures

### 9.1 Veto-player model

Every procedure is a set of **veto players** `V` (individuals or groups whose agreement is required) plus stages. The probability that a proposal `p` passes is

```
P_pass(p) = Π_{v ∈ V} σ( β_v · ( ΔU_v(p) + transfers_v − switching_cost_v ) )
```

where `ΔU_v(p)` is the player's utility change for veto player _v_ (computed from interests, not random), `transfers_v` side payments the proposer is willing to make (offices, concessions), and `switching_cost_v` the cost of departing from the status quo. More veto players, and larger ideological distance between them, narrow the set of feasible changes (Tsebelis, 2002). The **stages** and delays come from the pipeline in §3.3. The player sees the _expected_ `P_pass` through the lens's information mode, with uncertainty.

**Alternatives.**

| Option | Description                                               | Pros                                      | Cons                                          |
| ------ | --------------------------------------------------------- | ----------------------------------------- | --------------------------------------------- |
| A      | Scripted stages and fixed thresholds per archetype        | Easy to show and tune                     | Ignores who the veto players actually are     |
| **B**  | Veto-player model with archetype-specific stage templates | Realistic; same engine for all; traceable | Needs a veto-player generator for each polity |
| C      | Full agent negotiation among all actors                   | Maximum emergence                         | Computation, opacity                          |

**Recommendation: B.** The archetype's template sets which stages exist; the polity's actual groups (and their interests) set the veto players.

### 9.2 Procedures by archetype

| Archetype                    | Procedure (veto players)                                                                                | Stages (typical time)                                           | Costs (stocks) | Failure modes                                                        |
| ---------------------------- | ------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------- | -------------- | -------------------------------------------------------------------- |
| Band egalitarianism          | Consensus at the fire (all adults; threshold ≈ 0.8)                                                     | Raise, discuss, test in practice (seasons to years)             | `S_c`          | No decision (fission); leveling of the proposer                      |
| Chiefdom / big-man           | Chief's ruling with elders (elders, rival big-men)                                                      | Ruling, feast to ratify (weeks)                                 | `S_c`, `S_k`   | Followers desert; custom overrides                                   |
| Nomadic confederation        | Assembly of clan leaders acclaims the khan's edict (clan leaders)                                       | Edict, assembly, oath (months)                                  | `S_c`          | Clans ignore; secession                                              |
| Early / archaic state        | Royal or priestly decree (priests, palace officials)                                                    | Decree, rite, publication (weeks)                               | `S_a`, `S_l`   | Local officials ignore; reform proposals disguised as ritual         |
| Tributary empire             | Decree after memorials (court officials, religious authorities, tradition)                              | Draft, advisory memorials, decree, transmission (months)        | `S_a`, `S_l`   | Remonstrance; governors implement selectively; slow transmission     |
| City-state republic          | Assembly vote after council preparation (council, assembly majority; challenge procedures)              | Proposal, council, debate, vote (days to weeks)                 | `S_c`          | Demagogy; faction capture; review challenges                         |
| Theocracy                    | Council or doctrinal ruling (clerical hierarchy; secular rulers)                                        | Doctrinal study, council, promulgation (months to years)        | `S_c`, `S_l`   | Schism; heresy accusations                                           |
| Feudal polity                | Assent of the great vassals at a council (vassals; church)                                              | Summon, bargain, assent, charter (seasons)                      | `S_c`, `S_k`   | Refusal; renegotiation; charters bind the crown (Magna Carta-type)   |
| Mercantile absolutism        | Royal edict, registered by high courts; estates on taxes (courts, estates, guilds)                      | Edict, registration, remonstrance (months)                      | `S_k`, `S_f`   | Courts refuse registration; tax revolts                              |
| Colonial company-state       | Charter from the sovereign; company regulations by the board (sovereign, board, local rulers by treaty) | Board vote, dispatch, delay, local adaptation (months to years) | `S_k`, `S_a`   | Agents ignore; local resistance                                      |
| Liberal market capitalism    | Parliamentary bill (chambers, executive, courts, interest groups)                                       | Bill, committee, floors, signature, review (weeks to years)     | `S_c`, `S_f`   | Gridlock; capture by lobbies; judicial strike-down                   |
| CME / social democracy       | Tripartite pact first, statute second (peak associations, parliament)                                   | Negotiation, pact, bill (months)                                | `S_k`, `S_c`   | Pact collapse; employer exit                                         |
| Developmental state          | Executive decree and administrative guidance (bureaucracy, business elite)                              | Consultation with councils, decree, guidance (weeks)            | `S_a`, `S_k`   | Capture; discretionary arbitrariness                                 |
| Central planning             | Party congress and plenum draft, state organs ratify (politburo, central committee, ministries)         | Directive, plan draft, plenum, congress (months to years)       | `S_c`, `S_a`   | Factional deadlock; implementation distortion; reports mask failures |
| Market socialism             | Federal assembly with chambers of producers and territories (councils, republics)                       | Council deliberation, federal vote (months)                     | `S_c`          | Regional vetoes; stalemate                                           |
| Corporatist authoritarianism | Leader's decree after consulting peak associations (leader, associations, army)                         | Consultation, decree (weeks)                                    | `S_c`, `S_l`   | Associations resist silently; army veto                              |
| Single-party mobilizational  | Central committee resolution; state organs ratify (politburo, cadres, security)                         | Line-setting, campaign, regulation (weeks)                      | `S_c`, `S_a`   | Purges; cadre implementation by campaign rather than law             |
| Petro- / rentier state       | Decree after bargaining with client groups (ruling family, tribal elites)                               | Bargain, decree (weeks)                                         | `S_f`, `S_c`   | Subsidy reforms trigger unrest (rents are rights)                    |
| Cybernetic planning          | Council sets objectives; system implements (council, audit body)                                        | Objective revision, simulation, ratification (days)             | `S_a`, `S_l`   | Objective capture; model error                                       |
| Corporate sovereignty        | Shareholder vote on charter and bylaws (shareholders, board)                                            | Proposal, board, vote (weeks)                                   | `S_c`, `S_k`   | Hostile takeover; resident exit                                      |
| Algorithmic technocracy      | AI-drafted options, human ratification, citizen juries (ratifying body, audit)                          | Drafting, deliberation, ratification (days)                     | `S_l`, `S_c`   | Rubber-stamping; opacity                                             |
| Post-scarcity commons        | Deliberative assembly with AI-assisted drafting; executable rules (assemblies, stewards)                | Deliberation, rule compilation, audit (days to weeks)           | `S_c`, `S_l`   | Specification error; capture; apathy                                 |

### 9.3 Procedures in more detail

**Consensus (band).** The player proposes a change at the fire. Each adult's stance is computed from their interests and their trust in the proposer. If the share in favor is below 0.8, the proposal either dies or splits the band. A proposer who benefits disproportionately triggers leveling (Boehm, 1999). Success changes _practice_, and the norm `ν_c` drifts toward it (§8.1).

**Decree (tributary, mercantile, corporatist).** The ruler issues; the question is not "is it passed?" but **"what happens in the provinces?"** Transmission takes time (courier speed); each governor complies according to §6.2; the ruler sees compliance through `Legibility` with delays. Memorials from officials (the remonstrance tradition) are an information channel _and_ a veto: ignoring them costs `S_l` among the literate elite.

**Assent of vassals (feudal).**

```mermaid
sequenceDiagram
  participant K as Sovereign
  participant C as Council of great vassals
  participant V as Individual vassal
  participant A as Church
  K->>C: summon (cost: attention, travel season)
  C->>K: demands (privileges, charters)
  K->>V: offer fief, office or concession
  V-->>K: assent or refusal (utility-based)
  K->>A: seek ecclesiastical blessing
  A-->>K: support or opposition
  K->>C: issue ordinance or charter
  Note over K,C: Concessions made now bind later (S_k)
```

**Parliament (liberal, CME).** The player's verbs are drafting, whipping, bargaining and compromise. The expected `P_pass` is shown with poll uncertainty; lobbies add transfers; the courts can strike. Time is real: a bill may take several ticks (months).

**Party congress.** The leader sets the agenda in the politburo; factions bargain; the congress ratifies. The player controls direction but not detail; reports then flow back via `PlanReport` and filtered channels. Campaign mode bypasses statute and is faster but burns cadre trust.

**Referendum.** A proposal with a threshold (turnout, majority) goes to the electorate; campaigns shape information; the result raises `S_l` for the winning side's legitimacy but constrains the ruler (hard to reverse; risk of narrow majorities). In city-states the assembly is a more frequent version of the same.

**AI-drafted deliberation.** The system generates options with explicit trade-offs and uncertainty; assemblies or juries select, amend, and ratify; the chosen option is compiled to executable rules. The loop includes an **audit** stage (an independent model checks the compiled rules against the stated intent) because specification error is the main failure mode (§3.2).

## 10. Constitutions

A **constitution** is the part of the legal code whose clauses are **shielded** (`shield > 0`) and that defines the meta-law (GV domain): who can change what, by which procedure. Forms:

| Form                                | Era                   | Mechanism                                                                                  |
| ----------------------------------- | --------------------- | ------------------------------------------------------------------------------------------ |
| Customary or "ancient" constitution | Any                   | Unwritten balances (e.g. king and estates); changes by practice                            |
| Charters                            | Feudal onward         | A ruler's grant binding himself (Magna Carta, 1215); enforced by vassals' threat of revolt |
| Written founding document           | Late 18th c. onward   | Explicit text, amendment rule, shielded clauses; review by courts where provided           |
| Constitutional pact                 | Modern federal states | Compact among territorial units; vetoes by units                                           |
| Executable constitution             | Future                | Rules enforced by stewards, with amendments requiring human ratification                   |

Parameters: **entrenchment** (amendment thresholds and stages), **supremacy** (do shielded clauses override statutes?), **rights catalog** (raises `s` when enforced), **separation of powers** (number of veto players), **emergency clause** (suspension, GV11) and **review** (§7.2).

**Self-enforcement.** A constitution holds when violation would trigger a coordinated response from enough citizens or elites (Weingast, 1997): `P_hold = Φ((s·coordination − Gain_violation)/σ)`. This ties the constitution's survival to society power `s`: parchment barriers fail where `s` is low. A constitution's real lifespan in history is short: national constitutions have a median lifespan of about 19 years (Elkins, Ginsburg & Melton, 2009), so the game gives constitutions a replacement hazard that rises with unresolved `T`, crises and large shifts in the power distribution (a "constitutional moment" event).

**Amending shielded clauses.** Requires the procedure the clause defines (supermajority, multi-stage, referendum). A ruler can try **constitutional hardball** (court-packing, emergency decrees, plebiscites), at a cost in `S_k` and `S_l` that is higher where `s` is strong. This is the lawful analogue of coups in the regime transitions of [RegimeSystem.md](./RegimeSystem.md) §7: an illegal change of procedure is a "crisis → dual power" candidate.

## 11. Unintended Consequences and Loopholes

Law-making under uncertainty produces effects that the legislator did not intend (Merton, 1936). The game must not hide this; it must make it _legible_ after the fact.

### 11.1 Generators

| Generator               | Mechanism                                                                                   | Implementation                                                          |
| ----------------------- | ------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------- |
| Behavioral response     | Groups adapt to incentives with an elasticity `ε_g,c`                                       | Each clause has a hidden response profile; groups have adaptation rates |
| Evasion and avoidance   | Everyday resistance and avoidance (Scott, 1985); formal compliance with substantive evasion | `κ` (compliance) vs. `κ_sub` (substantive compliance)                   |
| Thresholds and bunching | Behavior clusters just below a legal threshold                                              | Clauses with notch parameters produce bunching, distorting statistics   |
| Definition gaps         | The law defines a category; actors reclassify                                               | Category parameters; arbitrage between categories                       |
| Enforcement asymmetry   | Easy-to-monitor behavior is policed; hard-to-monitor harms shift                            | Substitution into low-detection activities                              |
| Interaction conflicts   | Two clauses give contradictory incentives                                                   | Conflict check at enactment (warnings from advisors)                    |
| Measure becomes target  | A metric used for control stops measuring what it measured (Campbell, 1979)                 | Reported metrics diverge from true state (`PlanReport` bias)            |
| Lags                    | The effects appear after the political horizon                                              | Delayed effects scheduled by the clause                                 |

### 11.2 Examples

| Case                                          | Mechanism                                                                                                       |
| --------------------------------------------- | --------------------------------------------------------------------------------------------------------------- |
| England's window tax (1696)                   | Tax based on number of windows; households bricked up windows (avoidance, with health and housing side effects) |
| Diocletian's Edict on Maximum Prices (301 CE) | Price ceilings with weak enforcement produced hoarding and black markets                                        |
| Usury prohibitions                            | Lenders and merchants used bills of exchange and other forms to obtain interest in disguise                     |
| US Prohibition (1920–33)                      | Illicit supply chains, organized crime and weakened respect for law; repealed 1933                              |
| Sumptuary laws                                | Difficult to enforce; luxury consumption displaced to other categories                                          |
| Centrally set output targets                  | Managers distort what is reported or produced to meet the metric (Kornai, 1980; Weitzman, 1980)                 |
| Conscription with substitution                | The wealthy buy substitutes; the exemption index `x_c` rises; the draft becomes a legitimacy crisis             |
| Open ship registries                          | Regulatory arbitrage across jurisdictions; analogous in space to flag-of-convenience habitats                   |

### 11.3 Information and traces

Consequences are revealed according to the lens: statistics in `Exact` regimes show anomalies (bunching, shadow-economy estimates); a tributary emperor learns about the window-tax equivalent when registers shrink or when officials send memorials. Every "why did this happen?" trace lists the clause, the group response, the enforcement state and the information path by which the player learned it. Advisors can warn about likely loopholes in proportion to their competence, but they cannot be certain (the uncertainty is displayed).

## 12. Law Across Borders

Laws are partly the terms on which protocols run ([InterRegimeExchange.md](./InterRegimeExchange.md)). Law across borders has four patterns.

| Pattern                     | Mechanism                                                                                                                   | Example                                    |
| --------------------------- | --------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------ |
| Extraterritoriality         | An imposed clause (`origin = imposed`) exempts foreign nationals from local courts; the host's `T` and legitimacy loss rise | Unequal treaties (Treaty of Nanking, 1842) |
| Special jurisdictions       | A zone with a different code; internal regime border; the host must enforce both with limited `i`                           | SEZs; ports of trade                       |
| Reception and harmonization | Importing or aligning codes to ease exchange; large initial norm gap (§8.2)                                                 | Meiji reception; EU harmonization          |
| Jurisdictional arbitrage    | Actors choose the most favorable law (registry, charter, residency)                                                         | Open registries; digital residency         |

Protocol prerequisites are legal clauses: **market trade** needs property and contract clauses (PR6, MB5), convertibility (TR10) or a gateway; **clearing** needs a state trading monopoly (TR9); **SEZs** need TR11; **tribute** needs the status order (TR3, CZ4); **gift** needs none. A polity cannot speak a protocol whose clauses it lacks, and contamination (`κ_p` in InterRegimeExchange §4) may push it to adopt them.

## 13. Colony Charters in the Space Era

Light-lag prevents direct control ([EraProgression.md](./EraProgression.md) §4). A colony is governed by a **charter**: a legal code, valuation directives and protocol permissions written before departure and updated only slowly. The model resembles the colonial charters of early modern companies (Virginia Company, 1606; Massachusetts Bay, 1629; Hudson's Bay Company, 1670) and the self-made constitutions of colonists (Mayflower Compact, 1620; the Jamestown assembly of 1619), but with the stricter lag of space.

### 13.1 Charter contents

| Charter element              | Content                                                             | Typical settings                                           |
| ---------------------------- | ------------------------------------------------------------------- | ---------------------------------------------------------- |
| Sovereignty and jurisdiction | Who holds ultimate authority; registry jurisdiction (OST art. VIII) | Metropole retains / shared / colony self-governing         |
| Initial legal code           | Clauses in all 15 domains with strictness and shields               | Copy of metropole code; minimal safety code; commons-based |
| Property and resource regime | SP1–SP6 choice; royalties to the metropole                          | Use-rights with royalty; claim-by-use; common heritage     |
| Delegation schedule          | Which decision classes are local, by urgency                        | §13.2                                                      |
| Amendment and review         | Who can amend; sunset and renewal                                   | Sunset clause after N years; review at fixed intervals     |
| Reporting                    | Required dispatches; audit rights                                   | Low-bandwidth annual reports                               |
| Emergency powers             | Local authority to suspend clauses                                  | Life-support emergencies                                   |
| Exit and secession           | Conditions under which the colony becomes independent               | Population threshold; self-sufficiency; vote               |
| Protocol permissions         | Which exchange protocols the colony may open with others            | Metropole-only; free; licensed                             |
| Valuation directives         | What the colony should maximize (research, profit, population)      | Mission statements; may drift                              |

### 13.2 Delegation and lag

A decision class _k_ with required response time `T_k` (e.g. life-support failure: hours; resource allocation: weeks; constitutional amendments: years) can be retained by the metropole only if round-trip lag `2τ` is below `T_k`. The effective autonomy for class _k_ is

```
α_k = 1 − exp( − (2τ) / T_k )
```

| Link (one-way light time, approximate) | Order of magnitude | Practical consequence                                       |
| -------------------------------------- | ------------------ | ----------------------------------------------------------- |
| Earth–Moon                             | 1.3 s              | Near-real-time; the metropole can retain most decisions     |
| Earth–Mars                             | 3–22 min           | Operations are local; policy and finance by delayed message |
| Earth–Jupiter                          | 33–53 min          | Day-to-day local government; weekly policy cycles           |
| Earth–Saturn                           | 1.1–1.4 h          | Strong delegation; messages arrive as reports               |
| Earth–Neptune                          | ~4 h               | Effective self-government in all but long-term decisions    |
| Earth–Alpha Centauri                   | 4.37 years         | Complete autonomy; the charter is a historical document     |

**Charter drift.** Colonies develop **customary law** locally within a few generations (§8.1). The colony's de facto regime `R_col` moves toward its own practice; when `D = |R_col − R_charter|` exceeds a threshold and local autonomy is high, a **constitutional convention** event is triggered: the player chooses to renegotiate (new charter), accept independence, or coerce (very costly: supply, fleet, and legitimacy loss with other colonies). If the colony becomes independent, it appears as a new polity possibly in a new archetype (RegimeSystem §7). Colonies of different charters trade through delayed clearing and other protocols; **charter shopping** by settlers (choosing the most favorable jurisdiction) is a form of jurisdictional arbitrage.

### 13.3 Space property options (SP) in charters

| Option                         | Effect                                                            | Realistic constraint                                                    |
| ------------------------------ | ----------------------------------------------------------------- | ----------------------------------------------------------------------- |
| Non-appropriation + use rights | Resources extracted belong to the extractor; land cannot be owned | Consistent with OST art. II; contested definitions                      |
| Common heritage                | Benefits shared via an authority                                  | Few states have joined the Moon Agreement (1979); enforcement difficult |
| Claim by use                   | Occupation creates rights                                         | Conflicts with SP1; fosters rushes                                      |
| Company ownership by charter   | The charter company owns assets and sets terms                    | Resembles company-states (ArchetypeCatalog §5.10, §5.20)                |

The Outer Space Treaty (1967) also makes states responsible for national activities including by private actors (art. VI), which gives the metropole a continuing liability even when the colony drifts: another source of tension in the charter relationship.

## 14. How the Player Experiences Law-Making per Regime

| Regime lens                 | What you do                                                | What you see                                              | Friction and texture                                         |
| --------------------------- | ---------------------------------------------------------- | --------------------------------------------------------- | ------------------------------------------------------------ |
| Band                        | Propose at the fire; model a practice for others           | Mood, who speaks, who walks away                          | No statutes; success is a changed habit; failure is a split  |
| Chiefdom                    | Make rulings at the feast; gift to ratify                  | Reactions of kin and rivals                               | The law is your reputation                                   |
| Nomadic confederation       | Issue edicts to the assembly of clans                      | Banners at the gathering; who attends                     | Edicts hold while booty flows                                |
| Early state                 | Decree with ritual; commission the first records           | Storehouse tablets; scribes' tallies                      | Law and religion are the same act                            |
| Tributary empire            | Draft decrees, read memorials, wait for provincial answers | Delayed, filtered reports; registers that shrink or grow  | You write; nothing happens until it is carried out           |
| City-state republic         | Speak in the assembly; count votes                         | Vote forecasts; factions; speeches                        | Persuasion is the main skill                                 |
| Theocracy                   | Interpret doctrine; call councils                          | Clergy's positions; tithe flows                           | A law without sanctity is weak                               |
| Feudal polity               | Bargain with vassals; grant and withhold                   | A relationship graph; who has sworn and who has not       | Every law is a negotiation; concessions bind your successors |
| Mercantile absolutism       | Issue edicts; sell privileges; face remonstrances          | Treasury ledgers; court registration outcomes             | Law trades credibility for revenue                           |
| Company-state               | Draft regulations; petition for charter renewal            | Delayed dispatches; ledgers                               | Distance decides which of your laws exist                    |
| Liberal capitalism          | Draft bills, whip votes, anticipate court review           | Polls, committees, lobby pressure, compliance statistics  | Time-consuming; unpredictable; high visibility               |
| CME                         | Convene social partners and shape pacts                    | Association positions; compliance with wage norms         | Slow, consensual and sticky                                  |
| Developmental state         | Issue guidance and conditions to firms and agencies        | Firm-level data; bureaucratic memos                       | Informal power exceeds statute                               |
| Central planning            | Write directives and plans; chair congress                 | Plan matrix with confidence bands; reports of fulfillment | You command, but you cannot see whether it is done           |
| Market socialism            | Frame rules for councils; negotiate with republics         | Council votes; regional balance sheet                     | The law must persuade many bodies                            |
| Corporatist authoritarian   | Decree after consulting organizations; arbitrate           | Association reports; public-order indicators              | Silence is ambiguous; dissent is hidden                      |
| Single-party mobilizational | Set the line; launch campaigns                             | Cadre reports; campaign dashboards                        | Reports please the center; reality diverges                  |
| Petro-state                 | Allocate rents; bargain with clients                       | Revenue and client satisfaction                           | Reform means taking something away from someone with a claim |
| Cybernetic planning         | Edit objectives and constraints                            | Live flows; uncertainty bands; audit logs                 | A tiny change in the objective ripples everywhere            |
| Corporate sovereignty       | Propose bylaws; vote with shares                           | Share price; resident churn                               | Law is a product and a contract                              |
| Algorithmic technocracy     | Ratify or veto AI drafts; set values                       | Option explorer; provenance and audit tabs                | The risk is rubber-stamping what you cannot fully understand |
| Post-scarcity commons       | Write executable rules in the editor; run assemblies       | Rule simulations; commons indicators                      | The rule does what it says, not what you meant               |
| Alien regimes               | Interpret law in translation                               | Partially decoded glossaries                              | You cannot be sure that your "law" means theirs              |

Changing a regime changes the **law UI** along with it ([UserInterface.md](./UserInterface.md)): the editor of a parliament is not the editor of a band. On regime change the dual-power phase (RegimeSystem §7) keeps old and new procedures partially active, so the player is not suddenly without a way to legislate.

## 15. Interaction with Other Systems

| System                                                   | Interaction                                                                                                                           |
| -------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------- |
| [Economy.md](./Economy.md)                               | Clauses set property, labor, money, and trade parameters that feed solvers; enforcement cost and compliance affect output and revenue |
| [CultureAndReligion.md](./CultureAndReligion.md)         | Norm drift `ν_c`; religion clauses; legitimacy beliefs                                                                                |
| [WarAndDiplomacy.md](./WarAndDiplomacy.md)               | Military obligation clauses; treaty clauses; imposed law after war                                                                    |
| [ArtificialIntelligence.md](./ArtificialIntelligence.md) | AI agents use the same clause and veto model to evaluate proposals; AI domain clauses                                                 |
| [SpaceAndXenology.md](./SpaceAndXenology.md)             | Charters; space property; alien legal systems                                                                                         |
| [EventsAndNarrative.md](./EventsAndNarrative.md)         | Codification events, constitutional moments, crises driven by `T`                                                                     |
| [UserInterface.md](./UserInterface.md)                   | Law editors per lens; compliance and tension gauges; traces                                                                           |
| [Technology.md](./Technology.md)                         | Writing, printing, statistics and computing enable clause options and InfoModes                                                       |

## 16. Realism vs. Abstraction

| Where we abstract                                     | Why                                                              | Mitigation                                                                             |
| ----------------------------------------------------- | ---------------------------------------------------------------- | -------------------------------------------------------------------------------------- |
| Option ladders instead of full legal texts            | Real codes are vast; the game needs comparable choices           | Parameters (`θ`, scope, exemptions); text flavor generated from the clause             |
| Linear clause-to-vector effects `M_c`                 | Interactions among clauses are complex                           | Conflict checks; interaction terms for important pairs; calibrate against case studies |
| Compliance as a normal-CDF model                      | Real compliance has many causes                                  | Decomposed into detection, sanction, norm; each shown                                  |
| Enforcement classes E0–E4                             | The continuous capacity space is simplified into five thresholds | The `i_req` values are tunable data                                                    |
| Single norm value `ν_c` per clause                    | Cultures are heterogeneous                                       | Per-group norms for salient groups                                                     |
| Veto-player probabilities                             | Real bargaining is richer                                        | Names and interests of key players shown; uncertainty displayed                        |
| Constitutional hazard by `T`, crises and power shifts | Constitutional fate is multi-causal                              | Hazard is traceable to components                                                      |
| Space charters and light-lag autonomy formula         | No empirical base                                                | Based on delays and urgency classes; parameters labeled speculative                    |
| Illustrative rates (0.03, 0.08 per year, etc.)        | No measured values                                               | Calibrate against historical case studies; show ranges in UI                           |

## 17. Proposed Changes to Existing Docs

- **CoreSimulation.md §5**: replace the short Law section by a pointer to this document; add the compliance and tension formulas to the shared world model.
- **RegimeSystem.md**: link the "law procedure" slot to §9; add `T` as a first-class quantity; note that `i` is not legislated.
- **InterRegimeExchange.md**: add the legal prerequisites of protocols (§12) and the extraterritoriality clause as a standard component of unequal treaties.
- **Architecture.md**: add a `law` module in `histsim_core` (Clause, Code, Enforcer, Procedure, Court) with the veto-player engine; the prototype's `tension` can be computed from `Σ ω θ (1 − κ)` as the first step.
- **EraProgression.md §4**: reference §13 for the charter structure and the delegation formula.
