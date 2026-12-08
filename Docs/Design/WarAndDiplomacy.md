# War and Diplomacy

> Design draft v0.2. Japanese version: [WarAndDiplomacy.ja.md](./WarAndDiplomacy.ja.md). Overview: [Overview.md](./Overview.md)

Related documents: [RegimeSystem.md](./RegimeSystem.md) (lenses, agency currencies), [InterRegimeExchange.md](./InterRegimeExchange.md) (protocols, dependency), [CoreSimulation.md](./CoreSimulation.md) §3 (the short war summary this document expands), [ArtificialIntelligence.md](./ArtificialIntelligence.md) (how non-player polities decide on war and treaties), [Economy.md](./Economy.md), [MapAndPopulation.md](./MapAndPopulation.md), [Technology.md](./Technology.md), [LegalCode.md](./LegalCode.md), [CultureAndReligion.md](./CultureAndReligion.md), [SpaceAndXenology.md](./SpaceAndXenology.md), [UserInterface.md](./UserInterface.md), [Multiplayer.md](./Multiplayer.md), [EventsAndNarrative.md](./EventsAndNarrative.md).

## 1. Problem and Principles

War and diplomacy are the main place where polities with incompatible regimes collide ("the border is the game", P2). The design priority (realism > immersion > plausibility > entertainment) gives six rules for this document:

1. **War is a bargaining process that failed or succeeded, not a score contest.** Fighting reveals information and shifts bargaining power; peace is an agreement inside a bargaining range (Fearon, 1995; Schelling, 1960; Clausewitz, 1832).
2. **Armies are made by a society, not bought from a menu.** Force size and quality are limited by surplus, demography, administrative capacity and the consent structure of the regime (Tilly, 1990; Brewer, 1989).
3. **Logistics, distance and communication delay are first-class constraints** (van Creveld, 1977). A general who is a month from the capital decides alone.
4. **Battles are decided mostly by morale, cohesion and pursuit, not by attrition of bodies** (du Picq, 1880; Keegan, 1976; Biddle, 2004). Lanchester equations are used only as a casualty generator inside this frame.
5. **The player knows what a ruler of that regime and era could know.** Enemy strengths are estimates with ages and error bars; the AI is under the same limits (see [ArtificialIntelligence.md](./ArtificialIntelligence.md)).
6. **Atrocity is a consequence, never an optimal mechanic** (section 12).

### 1.1 War Pipeline

```mermaid
flowchart LR
  A["Grievance / opportunity<br/>(bargaining failure)"] --> B["Casus belli and legitimacy"]
  B --> C["Mobilization<br/>(regime-specific force generation)"]
  C --> D["Deployment and supply<br/>(logistics, command delay)"]
  D --> E["Contact: battle / siege / raid / blockade"]
  E --> F["Attrition, disease, exhaustion"]
  F --> G{"Bargaining range<br/>reached?"}
  G -- no --> D
  G -- yes --> H["Peace treaty<br/>(cession, indemnity, protocols)"]
  H --> I["Occupation, insurgency, compliance"]
  I --> A
```

### 1.2 Scale Model

The simulation never tracks individual soldiers. The unit of play is a **Formation** (a war band, a host, an army, a fleet, a wing, an orbital squadron):

| Field         | Meaning                                                                                                              |
| ------------- | -------------------------------------------------------------------------------------------------------------------- |
| N             | Strength by arm (foot, mounted, missile, artillery, ships, aircraft, ... by era)                                     |
| q             | Quality: training, equipment, experience (0–1 for each arm)                                                          |
| C             | Cohesion (0–1): the will and ability to keep fighting as a unit; this is the quantity that breaks in battle          |
| S             | Supply state (fed / strained / starving) and carried days of supply                                                  |
| D             | Doctrine profile (section 5.4)                                                                                       |
| L             | Commander: competence, initiative, loyalty, and the orders held (with their age)                                     |
| Origin & tier | Which regime mechanism raised it (levy, retinue, mercenary, standing, conscript) — determines consent and break rule |

Formation size scales with era (10–50 fighters for a band raid; thousands for a host; hundreds of thousands for an industrial army group), so the number of formations on the map stays manageable (roughly 5–200 per polity).

## 2. Military Organization by Regime and Era

### 2.1 Catalog

| Mode                                   | Typical regime / era                                                | Raised by                                                      | Size ceiling (share of population, rule of thumb)                                                          | Consent / control issue                                                                                                                              | Cost structure                                                                        |
| -------------------------------------- | ------------------------------------------------------------------- | -------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------- |
| **Raiding party / war band**           | Band, chiefdom; all eras                                            | Volunteers around a respected raider; revenge obligations      | Up to ~5–10% of adult males per raid; never sustained                                                      | Voluntary; the leader has no coercion; a failed raid costs consensus (Keeley, 1996; Chagnon, 1988)                                                   | Opportunity cost of foraging time                                                     |
| **Warrior retinue / household troops** | Chiefdom, early state, feudal lord                                  | Personal bond, gift-giving, feasting                           | Hundreds                                                                                                   | Loyalty bought by gifts; the retinue follows the _person_, not the office                                                                            | Redistribution (feasts, arms, plunder share)                                          |
| **Citizen militia**                    | City-state republic, early Rome, Greek poleis                       | Assembly summons property-owning citizens                      | 10–20% of the population are eligible; seasonal                                                            | Citizens vote on war; campaign season conflicts with harvest; hoplite-style cohesion                                                                 | Citizens equip themselves                                                             |
| **Tributary levy / corvée army**       | Tributary empire                                                    | Quota per province or household registry (legibility-limited)  | 1–3% sustained; up to ~5% for one campaign                                                                 | Quality varies; governors under-deliver or hide men; revolts if quotas exceed harvest tolerance                                                      | Granary reserves (grain is the hard currency)                                         |
| **Feudal levy**                        | Feudal polity                                                       | Each vassal decides how many to send, for how long             | Hundreds to a few thousand per great lord; service often capped (an often-cited norm is ~40 days per year) | **Needs consent.** Vassal acceptance is a probability based on Favor, legitimacy of the cause, and feudal duty; the host dissolves when terms expire | Mostly borne by vassals; the crown pays for extended service                          |
| **Nomadic cavalry host**               | Nomadic confederation                                               | Clan chiefs bring mounted archers; tied to herd mobility       | Whole male population is a reserve (~10%+); no training gap                                                | Clan loyalty and charisma; splits at succession (Turchin et al., 2013)                                                                               | Almost zero standing cost; requires pasture and loot                                  |
| **Mercenary / condottieri**            | Hellenistic, post-classical Italy, early modern (Thirty Years' War) | Contract with a captain (condotta)                             | Limited by cash and credit, not demography                                                                 | Principal–agent problem: desertion at unpaid wages, plunder, defection (Machiavelli, 1532); loyalty falls when arrears rise                          | High cash cost; paid before the campaign                                              |
| **Professional standing army**         | Mercantile absolutism, Roman imperial army, Qing banners            | Permanent pay, barracks, state arsenals                        | 0.5–2% of the population                                                                                   | Political risk (praetorian coups); requires fiscal-military state (Brewer, 1989)                                                                     | Permanent tax burden; ~half or more of state revenue in war-prone early modern states |
| **Mass conscription**                  | National states, 1790s–                                             | Universal obligation with a registry, reserves, trained cadres | 5–10% in peace-time reserves; 10–20% total mobilization in industrial wars                                 | Requires nationalism / legitimacy, railways for mobilization timetables, civil bureaucracy; casualty sensitivity                                     | Lost output; welfare for families                                                     |
| **Professional / all-volunteer**       | Late liberal capitalism, CME                                        | Market wages, contractors                                      | 0.3–1%                                                                                                     | Casualty aversion; electoral accountability; contractor costs                                                                                        | High per-capita cost; capital-intensive                                               |
| **Mass party-state army**              | Central planning                                                    | Conscription + party control (political officers)              | Up to 10–15%; massive reserve and armaments sector                                                         | Dual command; political reliability trades off against initiative; opaque reporting inside the army                                                  | Priority sector in the plan                                                           |
| **Nuclear forces**                     | After 1945                                                          | Strategic weapons programme, survivable delivery               | A few hundred to thousands of weapons; _not_ a manpower matter                                             | Command-and-control and safety risk; deterrence logic (section 11.8)                                                                                 | Very high fixed cost; low marginal cost                                               |
| **Automated / networked forces**       | Information and Solar eras                                          | Capital, compute, industrial base                              | Decoupled from population                                                                                  | Speed beats human decision latency; accountability and escalation risks; software vulnerability                                                      | Capital + energy + compute                                                            |
| **Space forces**                       | Solar era                                                           | Orbital industrial base                                        | Tens to thousands of crew; platforms                                                                       | Light-lag autonomy; orbital debris (Kessler cascade) as an area-denial side effect                                                                   | Delta-v budgets; launch costs                                                         |

### 2.2 Force Generation from Economy and Demography

The maximum sustainable fraction of the population under arms is limited by the surplus that can feed non-producers:

```
m_max = min( m_surplus , m_admin , m_legit ) × m_tech
m_surplus = σ_surplus / (c_soldier / c_subsistence)
```

- `σ_surplus` — share of output beyond subsistence (from [Economy.md](./Economy.md)); `c_soldier / c_subsistence` — consumption ratio of a soldier (food + equipment; ~1.3 pre-industrial, higher with machines).
- `m_admin` — administrative reach: the legibility of the registry (tributary), the vassal network (feudal), the draft bureaucracy (conscription). Without a census a state cannot conscript; a feudal king cannot exceed what vassals consent to.
- `m_legit` — the share of the population willing to serve given legitimacy of the cause and the regime's legitimacy mix (Weber, 1922).
- `m_tech` — modifiers by technology: horse and stirrups, railways (rapid mobilization), mechanization (fewer men per unit of power).

**Example numbers.** A pre-industrial agrarian state with σ_surplus = 0.2 and c ratio 1.3 supports ≈ 15% in principle; in practice m_admin cuts this to 1–3%. Industrial Germany 1914 mobilized roughly one fifth of its population over the war — possible only with railways, registries, and legitimacy.

**Generation time.** Each mode has a different lag: war band (days), levy (weeks of assembly time, scaling with distance and `m_admin`), mercenaries (months, cash-limited), conscript army (mobilization timetable), professional forces (years of training), nuclear / automated (years of industrial investment). This means defense planning horizons differ per regime (see [ArtificialIntelligence.md](./ArtificialIntelligence.md) §9).

**Opportunity cost.** Mobilized people leave production. Seasonal mobilization (harvest conflict) and long-term mobilization (labor shortage, inflation, women's labor entry in industrial total war) feed the Economy through the Pop occupations in [MapAndPopulation.md](./MapAndPopulation.md).

### 2.3 Alternatives: How to Represent Consent in Feudal Levies

| Option | Description                                                                   | Pros                                                    | Cons                                     |
| ------ | ----------------------------------------------------------------------------- | ------------------------------------------------------- | ---------------------------------------- |
| A      | The levy is a fixed percentage of vassal strength, ordered by the ruler       | Simple                                                  | Erases the defining feature of feudalism |
| **B**  | Each vassal agent decides troops and duration by utility; the ruler persuades | Realistic; interacts with the Favor ledger and factions | More computation; needs vassal AI        |
| C      | Probabilistic compliance only                                                 | Cheap                                                   | Hides causes; weak "why" trace           |

**Recommendation: B**, using the faction/AI machinery of [ArtificialIntelligence.md](./ArtificialIntelligence.md) §11. The summons UI shows each vassal's promised contingent and the _reason code_ ("refuses: cause is dynastic, not defensive; owes 12 favors; own border threatened").

## 3. Logistics and Supply

Following van Creveld (1977): supply, not battlefield genius, usually determines how far and how long an army can operate.

### 3.1 Model

Each formation consumes `c_d` per day (food ≈ 1.5–2.5 kg/person-day; fodder ≈ 10 kg per horse-day; water; later fuel, ammunition, spare parts). Supply arrives through four sources:

| Source                            | Mechanism                                                         | Limits                                                                                        |
| --------------------------------- | ----------------------------------------------------------------- | --------------------------------------------------------------------------------------------- |
| **Carried**                       | Days of supply with the formation (porters, pack animals, wagons) | Carriers eat their own load: a porter-supported column runs out of margin at a bounded radius |
| **Foraged / requisitioned**       | Local surplus of the province × season × share the army may seize | Depletes the province, angers the population (insurgency, flight), requires dispersal         |
| **Depot / magazine chain**        | Fortified stores with escorted convoys                            | Convoys can be raided; capacity depends on roads, rivers, wagons                              |
| **Sea / river / rail / pipeline** | Bulk transport at low cost                                        | Needs control of the corridor (naval control, railhead, bridges); fixed capacity              |

**Reach by land transport.** A column carrying its supplies by animal haulage loses a fraction of the load each day to the carriers' own consumption, so delivered supply at distance `d` from the depot is

```
S(d) = S_0 × max(0, 1 − d / D_max)         D_max = L_load × v_trans / c_carrier     (per carrier type)
```

The result is a _radius of action_ (a few marches for pack-animal supply) that the UI draws as a supply-range overlay. Water and rail extend `D_max` by an order of magnitude, which is why rivers, canals and railheads drive campaign geography.

**Concentration versus dispersion.** An army must concentrate to fight but disperse to forage: a formation's foraging yield is proportional to the area it can cover; the supply penalty rises with strength/area. The player (and AI) therefore trades _combat power_ for _feeding_; the Napoleonic pattern ("disperse to live, concentrate to fight") follows from the model rather than being scripted.

**Supply states.** `fed → strained → starving`. Strained supply reduces cohesion regeneration and raises desertion; starving cuts cohesion (`dC/dt` loss), spreads disease and drives plunder (which can degenerate into atrocity, §12).

### 3.2 Logistics by era

| Era / system    | Dominant means                          | Typical radius and limit                                                                        |
| --------------- | --------------------------------------- | ----------------------------------------------------------------------------------------------- |
| Foraging bands  | Carry little, live off the land         | Home range; raids are 1–5 days from camp                                                        |
| Antiquity       | Granaries, rivers, sea; animals         | Armies follow river valleys and coasts; winter quarters                                         |
| Post-classical  | Foraging + castles as depots            | Castle networks create defended supply nodes                                                    |
| Early modern    | Magazines, contractors, wagons          | Fixed lines between magazines; sieges dominate because armies are tied to depots (Parker, 1988) |
| Industrial      | Railways, steamships, telegraph         | Rail extends reach; rail gauge differences and the railhead limit offensives                    |
| Mechanized      | Trucks, fuel, ammunition                | Fuel logistics dominates operational tempo; air supply, pipelines                               |
| Information era | Precision munitions, global sustainment | Contractor chains; vulnerability of satellite / cyber infrastructure                            |
| Space           | Delta-v, propellant depots              | Transfer windows; supply is _pre-positioned_                                                    |

### 3.3 Interaction with other systems

Supply draws on [Economy.md](./Economy.md) stocks (grain, fodder, fuel, munitions); blockade and embargo interact with [InterRegimeExchange.md](./InterRegimeExchange.md) channels (an army dependent on imported iron is subject to sanctions, §11.7). Planned economies appear strong in mobilization but have material-balance gaps in the army's supply chain when reports are biased ([RegimeSystem.md](./RegimeSystem.md) §5.5).

## 4. Command Delay and Fog of War

### 4.1 Command delay

Every order travels. Delay `τ = d / v_msg + t_staff + t_interp`, where `v_msg` depends on the era:

| Era                            | Message mean (rough)                      | Consequence for the ruler                                                                                                                |
| ------------------------------ | ----------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------- |
| Pre-writing                    | Runner / signal fire / call               | Command is face-to-face; war leaders lead from the front                                                                                 |
| Antiquity                      | Foot messenger, rider, relay post, beacon | Days to weeks across a province; Herodotus describes the Persian Royal Road relay as the fastest known (days for ~2,500 km, as reported) |
| Post-classical to early modern | Riders, ship letters                      | Weeks for distant theaters; the commander improvises                                                                                     |
| Industrial                     | Telegraph, undersea cables (mid-19th c.)  | Hours; politicians tempted to micromanage; rail timetables rigid                                                                         |
| Information era                | Radio, satellite                          | Near-real-time; micromanagement and information overload                                                                                 |
| Space / interstellar           | Light speed: minutes to years             | Orders cannot arrive in time; mission-type orders and charters (see [EraProgression.md](./EraProgression.md) §4)                         |

### 4.2 What the player controls: intent, not puppet strings

The player issues **orders** (objective, route, rules of engagement, timing) and **intent** (what to achieve; what is acceptable risk). Subordinate commanders execute plans using the _latest orders they hold_ and the local situation they see. If the order is stale, the commander either follows it, adapts within the intent (according to his _initiative_ and the doctrine's decentralization), or deviates (according to loyalty and ambition). The UI shows the age of every order ("this order reaches Army B in 11 days") and the commander's disposition. This is the war-time embodiment of the "tempo" slot of each Governance Lens.

| Regime             | Command style                                                               | Consequence                                                         |
| ------------------ | --------------------------------------------------------------------------- | ------------------------------------------------------------------- |
| Band / chiefdom    | Leader-by-example; no formal command                                        | Cannot hold a plan against raiders' opportunism                     |
| Tributary          | Centralized orders from the court; generals watched by eunuchs / inspectors | Slow; strong political control; low initiative                      |
| Feudal             | Council of lords; each lord commands his own contingent                     | Plans negotiated; the host may split                                |
| Liberal capitalism | Civilian oversight; professional staff; real-time contact later             | High initiative within civil limits; political micromanagement risk |
| Central planning   | Party control; dual command                                                 | Decisive on set-piece mobilization; brittle when the plan fails     |

### 4.3 Fog of war

The player sees enemy formations as **contact reports**: a position estimate with age, strength estimate `N̂ = N × exp(ε)` where `ε ~ N(0, σ_i²)` shrinks with scouts, cavalry screens, spies, signal intelligence, aerial or satellite reconnaissance. Reports are **stale** (a rumor from three weeks ago is shown as such) and can be **deceptive** (feints, decoys, counter-intelligence). The same machinery estimates enemy morale, supply and doctrine — the player never sees the true `C` of an enemy force but may see symptoms (retreat, foraging detachments, camp disease).

- _Knowledge of Partner_ ([InterRegimeExchange.md](./InterRegimeExchange.md) §3) also governs military intelligence about a neighbor: embassies, trade channels and spies shrink σ.
- The AI works with the same contact reports ([ArtificialIntelligence.md](./ArtificialIntelligence.md) §3). No omniscience.

## 5. Combat Resolution

### 5.1 Why battles are decided (realism notes)

Historical evidence shaping the resolver:

- **Most casualties in premodern battles occurred during the rout and pursuit**, after cohesion broke, not during the engagement of intact lines (du Picq, 1880; Keegan, 1976). The winner often lost a few percent; the loser lost far more, mostly after turning their backs.
- **Cohesion, not annihilation, ends fights.** Units usually quit well before being exterminated (Keegan, 1976).
- **Doctrine and force employment determine outcomes in modern combat more than numerical ratios** — "the modern system" of cover, concealment, dispersion and combined arms (Biddle, 2004).
- **Numbers still matter, and favor the larger side only in the right setting.** Lanchester's equations capture the aggregation effect of fire concentration but fit historical battles poorly when taken naively (Lanchester, 1916; Dupuy, 1979; Epstein, 1985).
- **Surprise, terrain, supply and morale are often decisive and unmodeled by pure attrition models.**

### 5.2 Approach — Options

| Option | Description                                                                     | Pros                                                | Cons                                                                 |
| ------ | ------------------------------------------------------------------------------- | --------------------------------------------------- | -------------------------------------------------------------------- |
| A      | Pure Lanchester attrition (strength × quality, loser = reduced to zero)         | Simple, well-known                                  | Unhistorical; ignores morale and pursuit; produces "death of armies" |
| **B**  | **Hybrid: Lanchester-type casualty generator + cohesion model + pursuit phase** | Keeps a transparent equation, adds the real decider | More parameters; needs calibration                                   |
| C      | Agent-level tactical simulation                                                 | Maximum fidelity                                    | Heavy; conflicts with the strategic scale; opaque                    |

**Recommendation: B.** The resolver is deterministic given the seed, explainable (it emits a cause breakdown), and cheap.

### 5.3 Resolver

Terms: sides A and B; strengths `N_A, N_B`; quality `q`; cohesion `C`; terrain `T`; doctrine `D`.

**Engagement structure.** The number of men that can actually fight is limited by frontage: `N_eng = min(N, W × ρ)` with frontage `W` determined by terrain and formation depth. Narrow fronts (pass, bridge, line of shields) produce _linear-law_ (duel-like) conflict where numbers matter little; open ground with ranged fire produces _square-law_ conflict where numbers matter greatly (Lanchester, 1916). The game uses a continuous generalization:

```
casualties inflicted on A per day:   ΔA = κ · e_B · N_eng,B^(1-θ) · N_eng,A^θ
e_B = q_B · weapon_lethality · terrain_attack_modifier · doctrine_fit · supply_factor
```

where `θ ∈ [0,1]` interpolates between linear (θ = 1) and square (θ = 0) laws according to how much of the force can concentrate fire. The point is not the exact functional form but that **the exponent is derived from weapon range, frontage and formation**, not set arbitrarily. For irregular warfare and insurgency the Deitchman (1962) guerrilla model is used (§9).

**Cohesion dynamics.** Cohesion is the quantity that breaks:

```
dC/dt = − γ_cas · (casualty rate / N)  − γ_shock · [flank, surprise, unexpected arm]
        − γ_fatigue · march_days − γ_supply · [strained, starving] − γ_leader · [commander lost]
        + ρ_disc · discipline + ρ_rally · [leader present, success, victory news]
```

A formation **breaks** when `C < C_break`. `C_break` depends on the origin of the troops: citizen and elite household troops have high thresholds; hastily raised levies and mercenaries with arrears have low thresholds; mass-ideology armies (nationalism, party loyalty) hold longer but break collectively. This keeps Weber's legitimacy and Sahlins' reciprocity structure inside the battle: a band's war party does not stand to the death because kin obligations punish it, while a feudal host dissolves if its lord is killed.

**Pursuit.** After a break, the winner's mobile force and the loser's remaining cohesion determine losses:

```
pursuit_loss_fraction = ρ_p · (mobility_winner − mobility_loser)+ · (1 − C_loser) · terrain_openness
```

Cavalry in antiquity and the early modern period, motorized forces and aircraft in the industrial era create the "annihilating" victories (e.g., Cannae-type, Hattin-type outcomes) that are in fact _pursuit_ outcomes.

**Outputs and explanation.** Every battle returns a **battle report** with causal weights, e.g.: "Army B lost (cohesion broke at hour 5). Contribution: flank surprise 38%, supply strain 22%, terrain 15%, numerical disadvantage 12%, leader death 8%, doctrine mismatch 5%." The UI "why" panel shows what the player could know (own side exact; enemy estimated) — see [UserInterface.md](./UserInterface.md).

### 5.4 Terrain, Technology, Doctrine

| Factor     | Effects                                                                                                                                                                                                                                                                      |
| ---------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Terrain    | Frontage (`W`), visibility (fog), mobility (pursuit and march), cover (lethality modifier), supply (forage richness), disease environment; rivers and passes as chokepoints; weather and season (mud, monsoon, winter)                                                       |
| Technology | Weapon lethality and range (θ), armor, mobility (horse, rail, motor), communications (command delay), medicine (non-battle losses), fortification and siege tech (§6)                                                                                                        |
| Doctrine   | Profile across **shock / fire / maneuver / attrition / dispersion / combined arms / decentralization**; derived from regime and history (e.g., steppe horse-archer mobility, phalanx cohesion, Prussian drill). Doctrine takes time to change and requires institutional fit |
| Training   | Raises discipline and `C_break`; costs time and money; lost in rapid expansion (Biddle, 2004)                                                                                                                                                                                |

Doctrine is an _adaptive trait with inertia_: shifting from feudal shock cavalry to massed infantry firepower takes decades and requires a regime that can fund and discipline it (cf. the "Military Revolution" debate; Roberts, 1956; Parker, 1988).

## 6. Sieges and Fortification

| Method         | Mechanism                                                                                                                    | Notes                                                                                           |
| -------------- | ---------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------- |
| Blockade       | Starvation: time to surrender `T = stores / (garrison + civilians) × c`, extended by relief and smuggling                    | Besieger disease and supply costs usually rise with time; a siege army that starves first loses |
| Assault        | Escalade, breach; casualties heavy for the attacker on intact defenses                                                       | Cohesion of the garrison and the quality of walls vs. artillery                                 |
| Sapping/mining | Engineering skill reduces assault casualties                                                                                 | Needs technical personnel                                                                       |
| Bombardment    | Gunpowder artillery nullifies medieval masonry; defenders respond with bastion fortresses (_trace italienne_) (Parker, 1988) | Defense/offense balance swings with technology                                                  |
| Relief         | A field army can force a decision                                                                                            | Strategic interplay: the besieged hold to draw an army into battle                              |

Fortresses also **anchor logistics**: they control roads and rivers and function as depots. Siege outcomes are reported with the cause chain (starvation / breach / betrayal / relief). Walls are provincial assets with maintenance costs and a regime-dependent fiscal burden.

## 7. Naval, Air, Space Power

### 7.1 Naval

- **Sea control and lines of communication** matter more than decisive fleet battles (Mahan, 1890; Corbett, 1911). The model tracks _sea control_ per sea zone (contested, controlled, denied) and the ability to convoy, blockade, raid commerce and land troops.
- Era platforms: coastal canoes and rafts (bands crossing straits — Sunda/Sahul), oared galleys (bound to coasts and ports), sailing ships (wind regimes, seasons), steamships and ironclads, submarines, carriers, nuclear submarines.
- **Blockade** creates dependency effects ([InterRegimeExchange.md](./InterRegimeExchange.md) §8): a state whose food or fuel is sea-borne is vulnerable. Commerce raiding can bankrupt mercantile powers; naval superiority multiplies trade-protocol leverage (chartered companies).
- **Amphibious operations** need sea control, shipping capacity and a landing logistics chain; they fail from timing and weather as often as from enemy action.

### 7.2 Air

- **Air superiority** gates all other air activity. Strategic bombing is modeled with _realistic effectiveness_: coercive bombing of civilians seldom changes political decisions quickly, whereas **interdiction and attacks on specific bottlenecks** (oil, rail) can be effective (Pape, 1996). War exhaustion and rally-round-the-flag effects are tracked on the target.
- Air defense, early warning and logistics (airfields, fuel) create reach limits.
- Drones and autonomous aircraft reduce cost per sortie and casualty sensitivity — and shift decision timelines.

### 7.3 Space forces

Orbital control (surveillance, communication, navigation), anti-satellite weapons and debris cascades. Space forces are mostly _enabling_ for ground war in the information era and _primary_ in the Solar era. See [SpaceAndXenology.md](./SpaceAndXenology.md). The light-lag problem means orbital squadrons operate by mission orders.

## 8. Attrition, Disease and Non-Battle Losses

In premodern wars, non-battle losses typically exceeded battle deaths several times over (disease, exposure, hunger, desertion); disease killed more soldiers than combat in conflicts such as the Crimean War, and roughly two thirds of deaths in the American Civil War were from disease. Armies are also vectors for epidemics (McNeill, 1976).

```
attrition rate_per_day = h_base × density_factor × (1 − sanitation) × climate × (1 + supply_stress) × (1 + local_pathogen_load)
```

- Concentration (sieges, camps, winter quarters) and unfamiliar disease environments raise it; germ theory, vaccination, field hospitals, clean water and antibiotics reduce it by technology tier.
- Armies **carry** pathogens: contacts between populations with different immunities (conquest of the Americas; plague along trade routes) feed the epidemic model in [MapAndPopulation.md](./MapAndPopulation.md); returning armies seed home provinces.
- Desertion: rises with arrears, hunger, defeat, long service, harvest season; the regime's coercion capacity changes the rate.
- Replacement: casualties are replaced at the mobilization rate for the origin type (§2.2).

## 9. War Exhaustion, Occupation and Insurgency

### 9.1 War exhaustion

Exhaustion `E` (0–1+) aggregates (a) battle and non-battle casualties relative to the polity's loss tolerance, (b) economic strain (inflation, shortages, tax burden), (c) civilian suffering (blockade, bombing, occupation), (d) perceived progress (victory prospects, war score), (e) war-aim legitimacy decay. Mobilization of faction support depends on `E`:

```
dE/dt = w_c · casualty_rate/tol_cas + w_e · econ_strain + w_h · hardship − w_p · progress − w_l · legitimacy_of_cause
```

Exhaustion acts through the regime's **agency currency** (the "tolerance" differs by lens):

| Regime             | What exhaustion erodes                                           | Failure mode                                        |
| ------------------ | ---------------------------------------------------------------- | --------------------------------------------------- |
| Band               | Consensus; blood-debt fatigue                                    | Band splits, peace by exchange of gifts or marriage |
| Tributary          | Mandate (harvest failure and defeat read as heavenly withdrawal) | Provincial revolt, dynastic collapse                |
| Feudal             | Favor; vassals' feudal service expires                           | Host dissolves; vassals negotiate private truces    |
| Liberal capitalism | Political capital, approval; war finance (bond market)           | Electoral punishment; fiscal crisis; capital flight |
| Central planning   | Plan authority; unequal sacrifice generates opposition           | Shortages, legitimacy crisis, internal repression   |
| Post-scarcity / AI | Trust of assemblies                                              | Not a casualty problem; value conflict              |

### 9.2 Occupation

Each province has a **control level** `c_p ∈ [0,1]` by an occupier. Gaining control requires a garrison proportional to population, hostility and terrain; holding it requires collaborators, administration and legitimacy. Occupation can take forms depending on regime and aims: tribute extraction, absorption with local elites (empire's usual model), colonial administration, puppet regime, protectorate. Costs: garrison manpower, administrative personnel, ongoing unrest.

### 9.3 Insurgency

Insurgency risk grows with: rough terrain and weak state presence (Fearon & Laitin, 2003), grievance from atrocities or exploitation, ethnic/religious difference, external sponsorship and legitimacy deficit of the occupier. Insurgents fight with the Deitchman (1962) guerrilla attrition law, where success depends on the support of the population and the ability of the occupier to protect and to isolate insurgents rather than on the force ratio (Galula, 1964). The occupier's choices — integration, concessions, collective punishment — have consequences that feed section 12 (atrocity) and the long-run grievance memory in [CultureAndReligion.md](./CultureAndReligion.md).

## 10. War Aims, Casus Belli and Legitimacy

### 10.1 War aims by regime

| Regime                         | Typical war aims (own yardstick)                                                           | Peace preference                                 |
| ------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------------------ |
| Band                           | Revenge for killings, women/men exchange disputes, hunting-ground defense, plunder         | Compensation, marriage, gift settlement          |
| Chiefdom                       | Prestige, tribute, control of exchange routes                                              | Tribute and ritual submission                    |
| Tributary empire               | Tribute and submission (investiture), buffer zones, dynastic prestige, border pacification | Nominal submission accepted, rich gifts returned |
| Nomadic confederation          | Tribute from sedentary states, trade access, pasture; raids as extraction (Barfield, 1989) | Annual payments and markets (peace by tribute)   |
| Feudal                         | Dynastic claims, inheritance, feudal rights, ransom                                        | Marriage settlement, ransom, homage              |
| City-state republic            | Trade routes, security, hegemony, grain supply                                             | Treaties, tribute                                |
| Mercantile absolutism          | Colonies, bullion, monopolies, shipping routes                                             | Trade privileges                                 |
| Liberal capitalism             | Market access, resource security, protection of nationals' property, balance of power      | Unequal treaties; open markets; indemnity        |
| Central planning / party state | Ideological buffers, resource access, security glacis, bloc cohesion                       | Buffer regime, alignment                         |
| Post-scarcity / AI era         | Protection of commons and charters; rare-matter access; autonomy of colonies               | Charter amendments                               |

A **war goal** object lists claims (provinces, tribute, trade rights, regime change, destruction of an enemy capability), a priority, and a _feasibility estimate_. Goals set expectations for what each side will demand (and thus bargaining ranges) and the cost accepted.

### 10.2 Casus belli and legitimacy

Legitimacy of war is evaluated by two audiences (Fearon, 1994, on audience costs):

- **Domestic**: lens-specific. Honor and favor (feudal), mandate and ritual propriety (tributary), consensus (band), parliamentary and public approval (liberal), party line (planning).
- **International**: era-specific norms of justified war, held by the **international order** (§11.6): blood revenge and violation of guest-friendship (early), divine mandate or holy war, dynastic right, breach of treaty, defense of allies, protection of nationals, "civilizing mission" (historically used to justify colonial wars; presented as an in-universe rationale and judged by consequences), self-determination, Charter-based self-defense and Security Council authorization (post-1945), and (future) charter violations in space.

| Order / era               | Accepted justifications                                                    | Illegitimate acts                                    |
| ------------------------- | -------------------------------------------------------------------------- | ---------------------------------------------------- |
| Prehistoric reciprocity   | Revenge, bride disputes, resource violations                               | Unprovoked slaughter of a guest                      |
| Tributary order           | Punish a non-submitting or rebellious vassal; restore the order            | Attacking a loyal tributary                          |
| Feudal Christendom (e.g.) | Inheritance claim, rebellion, crusade (with papal blessing)                | Violating an oath                                    |
| Westphalian system        | Dynastic and territorial claims, balance of power                          | Broadly accepted war with _recognized_ states        |
| Colonial order            | Conquest of "non-recognized" polities (the legal fiction of terra nullius) | Fighting another "civilized" power without a pretext |
| UN order                  | Self-defense, Security Council authorization                               | Aggression, annexation by force                      |

**Effects of legitimacy** `λ_war ∈ [0,1]`: it scales mobilization willingness (`m_legit`), exhaustion dynamics, willingness of third parties to join or sanction (§11), and the legitimacy of the _peace terms_ later. Fabricating a casus belli is possible but carries exposure risk, a reputation cost and domestic tension.

## 11. Diplomacy

### 11.1 Recognition — who counts as a polity

Recognition is a **relation from observer to subject**, not a global property. Each polity holds a recognition matrix:

| Level | Meaning                                         | Effects                                                              |
| ----- | ----------------------------------------------- | -------------------------------------------------------------------- |
| 0     | Unknown / terra incognita                       | No contact; rumors only                                              |
| 1     | Known people, no standing (not an interlocutor) | May be raided, enslaved or displaced under era norms; no treaties    |
| 2     | Interlocutor (can exchange gifts, envoys)       | Gift/silent trade protocols, guest-friendship; treaties are personal |
| 3     | Recognized polity (treaties bind)               | Full protocols; casus belli rules apply                              |
| 4     | Equal (peer in the order)                       | Resident embassy, rank parity, mutual guarantees                     |
| 5     | Hierarchical (suzerain / vassal / tributary)    | Investiture, tribute, protection duties                              |

Which levels a subject receives depends on the observer's **recognition norms** (the order, §11.6): a band is a fully legitimate partner to neighboring bands, but an expanding agrarian state may at first treat it as a non-polity (a political choice, not a fact) — which changes legitimacy costs and consequences of its actions (see also section 12). Fazal (2007) shows how state death was affected by recognition norms; Krasner (1999) documents how recognition and sovereignty are "organized hypocrisy". The UI shows _each_ actor's recognition of others; the player can see which of its acts are considered acceptable by whom.

### 11.2 Envoys, embassies and information about others

| Mechanism                              | Era / regime                                         | Function                                                             |
| -------------------------------------- | ---------------------------------------------------- | -------------------------------------------------------------------- |
| Guest-friendship / hosting             | Bands to early states                                | Safe passage, gift reciprocity, rumors                               |
| Ad hoc envoys and heralds              | Antiquity, post-classical                            | Delivers messages; delay and personal risk; envoy inviolability norm |
| Tribute missions                       | Tributary order                                      | Exchange of status and goods; also trade (Fairbank, 1968)            |
| Resident embassies                     | Late 15th c. Italian states onward (Mattingly, 1955) | Continuous intelligence and negotiations; spying overlaps            |
| Foreign ministry, consuls              | Industrial era                                       | Formal channels, commercial reporting                                |
| Summit, hotline, intelligence agencies | 20th c.                                              | Crisis communication (reduces misperception)                         |
| Xeno-contact bureau                    | Interstellar                                         | Contact protocol (§11.10)                                            |

**Knowledge of Partner** `K_ij ∈ [0,1]` is the observer-specific quality of information about another polity. It rises with embassies, trade, intermarriage, spies, translators and shared language; it decays without contact. It determines the error `σ(K)` of estimates about partner valuation, military strength, internal stability and leader personality. Misjudging an adversary (Jervis, 1976) is a realistic cause of war in this model.

### 11.3 Alliances

| Type                      | Basis                                        | Binding force                                                 | Typical regimes             |
| ------------------------- | -------------------------------------------- | ------------------------------------------------------------- | --------------------------- |
| Kin and marriage alliance | Exchange of spouses, fosterage               | Personal ties; collapses with death or divorce; hostage value | Bands, chiefdoms, feudal    |
| Oath and sworn peace      | Religious oath                               | Divine sanction; reputation loss if broken                    | Early states, feudal        |
| Hegemonic league          | Dominant city / state leads allies           | Tribute / contribution; coercion                              | City-state systems, empires |
| Defensive pact            | Treaty                                       | Casus foederis (defined trigger)                              | Westphalian systems         |
| Bloc / collective defense | Institution with command and common doctrine | Integrated commands, forces stationed; deterrent credibility  | Cold War era                |
| Interstellar compact      | Charter                                      | Light-lag; pre-committed responses                            | Space era                   |

Alliances solve commitment problems and extend deterrence but cause **entrapment and abandonment dilemmas** (Snyder, 1984): the ally may drag you into a war you do not want or fail you when you need help. Alliance reliability is a _reputation-weighted belief_, not a flag. Each ally's decision to honor the alliance is simulated (utility, domestic factions, and reputation).

### 11.4 Vassalage, tributary hierarchy and marriage

- **Tributary hierarchy.** A suzerain grants _investiture_ and trade licenses; the vassal sends missions and tribute; ritual hierarchy reduces conflict costs when both sides accept the hierarchy (Fairbank, 1968; Kang, 2010). The UI for tributary regimes is a hierarchy ledger with ritual standing.
- **Feudal vassalage.** Personal homage, mutual obligations, enforced via the feudal Favor ledger; vassalage chains across polities produce overlapping loyalties (a king can be a vassal of another for a fief).
- **Protectorate, client state, dominion, colony.** Different layers of loss of sovereignty. Each has its own exchange protocol, tax, military, and recognition status.
- **Marriage alliances.** A dynastic marriage: dowry, claim on the partner's succession, and a _hostage_ effect (harm to your relative is harm to you). They also create succession risk (claims causing wars; Habsburg-style inheritance) and are a classic commitment device. In bands, exogamous marriage forms the information network (rumor channels, [RegimeSystem.md](./RegimeSystem.md) §5.1).

### 11.5 Reputation, credible commitment and the bargaining model of war

**Reference model** (Fearon, 1995). Two states bargain over a good valued 1 by each. If war occurs, state A wins with probability `p`, and each pays costs `c_A, c_B > 0`. A's war payoff is `p − c_A`, B's is `1 − p − c_B`. Because war is costly, there is always a range of peaceful settlements that both prefer to war: `x ∈ [p − c_A, p + c_B]`. War thus requires an explanation. Fearon identifies three rationalist ones:

| Mechanism                                               | Meaning                                                                             | Game manifestation                                                                                                               |
| ------------------------------------------------------- | ----------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------- |
| **Private information with incentives to misrepresent** | Each side knows its strength/resolve better than the other and has reason to bluff  | Estimates of enemy strength are noisy (§4.3); optimism makes `p̂_A + p̂_B > 1`; the bargaining range may appear empty to each side |
| **Commitment problems**                                 | Cannot credibly promise not to exploit later (power shifts; first-strike advantage) | Preventive war when a rising rival is expected to renege; offensive advantage; unenforceable treaties                            |
| **Issue indivisibility**                                | A stake cannot be split (but see below)                                             | Holy sites, successions, capitals; usually _socially constructed_ indivisibility by regime values                                |

Powell (2006) formalizes commitment problems under shifting power. The game uses this as the **basis for both the AI's war decision** ([ArtificialIntelligence.md](./ArtificialIntelligence.md) §10) **and the player-facing "bargaining panel"**: a diplomacy screen showing the estimated range (with confidence interval), the current claims, the power trend, and which of the three failure mechanisms is most likely active ("they overestimate their cavalry; they fear that your rising granary will tilt the balance within a decade"). Information-revealing actions (a limited battle, mobilization, a show of force, an embassy) shrink the uncertainty; costly signals (audience costs, mobilization) are credible because they cost something (Fearon, 1994).

**Reputation.** A polity's reputation is an observer-specific belief over its _type_ (reliable, resolute, treacherous, honorable). Each regime keeps its own measure: honor and oath record (feudal), face and ritual standing (tributary), creditworthiness (liberal capitalism; sovereign debt market), plan and treaty fulfillment (planning), reciprocity record (band). Breaking a treaty or a promise reduces trust, raising future costs of agreements (more guarantees, hostages, deposits are demanded). Reputation decays slowly and is local to audiences; its effect on third parties is not unconditional (empirically contested), so it is an observer-specific update with a prior, not a global score.

### 11.6 Blocs and international orders

An **International Order** is a rule set with members, a ranking and enforcement:

| Order                                        | Years                                | Rule set                                                                                                                             | Enforcement                                            |
| -------------------------------------------- | ------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------ |
| Customary kin networks                       | prehistory                           | Hospitality, bride exchange, revenge limits                                                                                          | Reputation; collective retaliation                     |
| **Tributary order**                          | Han–Qing, East Asia                  | Ritual hierarchy, investiture, tribute and trade licenses (Fairbank, 1968; Kang, 2010)                                               | Hegemon's prestige; rare punitive expeditions          |
| Mediterranean balance / leagues              | Hellenistic, Italy                   | Treaties, oaths, hostages                                                                                                            | Coalitions; religion                                   |
| Christendom + papacy                         | post-classical Europe                | Canon law; excommunication; crusades                                                                                                 | Church; coalitions                                     |
| **Westphalian system**                       | 1648-ish onward; developed gradually | Sovereign equality, non-interference, balance of power; the "peace of Westphalia" as a clean origin is a later myth (Osiander, 2001) | Balance of power; congresses; war                      |
| **Colonial empires**                         | 15th–20th c.                         | Tiered recognition; spheres of influence; conferences (e.g., Berlin Conference, 1884–85)                                             | Naval and military power; mutual recognition of claims |
| Concert and League                           | 1815–1939                            | Great-power consultation; collective security attempts                                                                               | Weak                                                   |
| **Cold War blocs**                           | 1947–1991                            | Alliances (NATO/Warsaw), clearing union (COMECON), proxy wars, nuclear deterrence (Westad, 2005)                                     | Mutual deterrence; bloc discipline                     |
| **UN-centered order and trade institutions** | 1945–                                | Charter; Security Council; financial and trade institutions                                                                          | Sanctions; veto-limited enforcement                    |
| Space and interstellar compacts              | future                               | Charters; commons governance                                                                                                         | Treaties; light-lag-limited                            |

An order is a **game object**: it defines recognition levels, legitimate casus belli, protocols that are "normal", rank, and who can sanction. Joining an order costs sovereignty and buys security/trade; leaving or contesting an order (revisionism) is a dramatic decision. Orders can coexist (a polity can be a tribute vassal in one order and a free agent in another). The long-run drift from tributary order to Westphalian and colonial orders is an _emergent effect_ of the military and economic balance, not scripted (Gilpin, 1981; Spruyt, 1994).

### 11.7 Sanctions and embargo via dependency

Sanctions use the dependency structure of [InterRegimeExchange.md](./InterRegimeExchange.md) (Hirschman, 1945; Keohane & Nye, 1977). The sender's effectiveness is:

```
Pain_target(t) = Σ_g  share_g × dep_g × (1 − subst_g(t)) × (1 − leak_g(t))
Cost_sender(t) = Σ_g  share_g × dep_sender,g × (1 − subst_sender,g(t))
Effect = Pain_target/Tolerance_target − Cost_sender/Tolerance_sender       (compare against the demand)
```

- `dep_g`: the target's reliance on the sender for good `g` (or the sender's control over a chokepoint such as finance, shipping insurance, standards, data, satellites; Farrell & Newman, 2019).
- `subst_g(t)`: substitution grows with time (import substitution, new suppliers, stockpiles); sanctions are strongest at the start.
- `leak_g(t)`: smuggling and third-party transshipment (black-market protocol, [InterRegimeExchange.md](./InterRegimeExchange.md) §5).
- Empirically, sanctions often fail to achieve major political goals (Pape, 1997; Drezner, 1999); the game reproduces this because _tolerance_ of the target (regime-specific: authoritarian leaders pass costs to society; rally effects) and substitution are included.
- Embargoes also trigger **autarky investments** and may change the target's regime vector (state monopolies strengthen despotic power).

### 11.8 Arms races, security dilemma and deterrence

- **Arms race.** Richardson (1960) dynamics for each pair: `dM_i/dt = k_i·M_j − α_i·M_i + g_i` (reaction to the rival, own fatigue/cost, grievance). Whether this is an actual "race" depends on regime priorities (planning allocates by priority; liberal capitalism allocates by budgets and elections).
- **Security dilemma** (Jervis, 1978): defensive measures look offensive when the _offense–defense balance_ is unclear. Observers see only capabilities, not intentions: the AI's threat assessment uses `K_ij` and a paranoia trait.
- **Deterrence** (Schelling, 1960; 1966): capability × credibility of retaliation. Deterrence by punishment works if the target believes the threat; conventional deterrence relies on the ability to deny. **Nuclear deterrence** (Jervis, 1989): second-strike survivability; crisis stability; escalation ladder (signals, alerts, tests, proxy confrontation); accidents and misperception risks; a _nuclear taboo_ that is itself a normative factor (Tannenwald, 2007). The player cannot "win" a nuclear exchange: the model shows civilizational collapse consequences (see [EventsAndNarrative.md](./EventsAndNarrative.md)).
- **Automated forces and speed**: compressed decision times raise accidental-escalation risk — modeled as a crisis-event probability depending on automation share and the existence of hotlines/protocols.

### 11.9 Peace treaties and imposed exchange protocols

**Peace as bargaining.** Peace talks open when both sides' updated beliefs overlap: war score (battlefield information) reduces the information gap (Fearon, 1995). Each side values the settlement vs its continuation payoff (exhaustion included). Third parties can mediate, guarantee, or sabotage.

**Treaty clause catalog** (each clause has a cost, enforcement mechanism and legitimacy effect):

| Clause                    | Description / historical example                                                                              | Enforcement / side effects                                                                                                                                                                                              |
| ------------------------- | ------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Cession                   | Territory transfer (e.g. Hong Kong, Treaty of Nanking, 1842)                                                  | Occupation, population grievances, irredentism                                                                                                                                                                          |
| Indemnity / reparations   | Payments over years (e.g. France's 5-billion-franc indemnity, 1871; Nanking indemnity)                        | Fiscal strain on the payer; occupation until payment; resentment                                                                                                                                                        |
| Tribute / vassalage       | Regular payment, investiture                                                                                  | Hierarchical recognition; exhaustion of payer                                                                                                                                                                           |
| Unequal treaty protocol   | Treaty ports, tariff autonomy loss, most-favoured-nation clauses, **extraterritoriality** (Nanking, Kanagawa) | Imposes the **unequal-treaty protocol** ([InterRegimeExchange.md](./InterRegimeExchange.md) §5): high volume, low friction, high contamination; legitimacy loss for the opened side; gains capture by foreign merchants |
| Demilitarization / limits | Cap on forces, fortresses dismantled, demilitarized zones                                                     | Inspection regimes; evasion; commitment problem if the weaker side cheats                                                                                                                                               |
| Regime change / puppet    | Installation of a government                                                                                  | Occupation costs; legitimacy; insurgency                                                                                                                                                                                |
| Hostages / marriage       | Exchange of hostages; dynastic marriage                                                                       | Personal commitment device                                                                                                                                                                                              |
| Trade concessions         | Market access, resource rights, shipping rights                                                               | Protocol imposition                                                                                                                                                                                                     |
| Prisoners and ransom      | Ransom, exchange                                                                                              | Feudal practice                                                                                                                                                                                                         |
| Recognition               | Recognition or non-recognition of a polity, a title, an annexation                                            | Changes recognition levels (§11.1)                                                                                                                                                                                      |
| War-guilt clause          | Formal blame                                                                                                  | Grievance memory; legitimacy of the treaty                                                                                                                                                                              |

**Compliance and commitment.** Treaties are weak: both sides can renege. Compliance mechanisms: occupation until paid, hostages, escrow, third-party guarantors, institutions, mutual dependency (trade ties raise the cost of aggression; Hirschman, 1945). A treaty's burden vs the loser's remaining strength determines **treaty durability**: harsh terms on a polity that remains strong create the commitment problem of revanchism. Burdens accumulate as _grievance memory_ in the Culture system, with a long half-life (generations).

**Imposed protocols and regime drift.** Imposed protocols run the contamination formula (§4 of InterRegimeExchange) with high coefficients; the regime vector of the opened side drifts, widening de jure/de facto gaps and creating a **domestic reformist or reactionary faction response** ([ArtificialIntelligence.md](./ArtificialIntelligence.md) §11).

### 11.10 First contact with aliens

The **first-contact protocol** is a staged diplomacy whose logic mirrors the band era:

1. **Detection and verification**: signal or probe with an uncertain interpretation; domestic debate (science, military, public, religious factions).
2. **Mutual-presence signaling**: minimal exchange ("we exist"), time lag of years.
3. **Gift exchange**: the only protocol needing no shared unit of account ([InterRegimeExchange.md](./InterRegimeExchange.md) §5); builds `K_ij` slowly.
4. **Decoding the valuation function** (xenology; [SpaceAndXenology.md](./SpaceAndXenology.md)): reduces σ for their preferences, enabling xeno-protocols.
5. **Recognition negotiation**: recognition level 2→3 requires shared understanding of commitments; treaty enforcement is uncertain.
6. **Settled coexistence or conflict.**

War risk under Fearon's logic is **structurally high**: extreme private information (σ large), huge distances (commitment is hard to verify), and potentially irreconcilable hidden axes. Realistic mitigations are _information revealing_ acts and _credible commitment through pre-registered action_ (charters, open-source sensors), which the player can choose to adopt. Humanity's own history of first contacts between recognized and unrecognized polities (§11.1, §12) is displayed as the explicit analogy.

### 11.11 Diplomacy UI by regime

| Regime / archetype     | Diplomatic UI paradigm                                                               | What it emphasizes                                                                   |
| ---------------------- | ------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------ |
| Band                   | Campfire visits, gift basket, kinship diagram, rumor map                             | Reciprocity, marriage, hospitality; no "declare war" button, only escalation of feud |
| Chiefdom               | Feast hall, prestige-gift ledger                                                     | Gifts and rank                                                                       |
| Tributary empire       | Court ritual calendar, investiture and tribute ledger, envoy reception scroll        | Ritual standing, hierarchy; "face"                                                   |
| Feudal                 | Relationship graph with marriage and oath edges; council chamber                     | Personal bonds, claims, marriage                                                     |
| City-state republic    | Assembly debates; embassy speeches                                                   | Votes, factions, orators                                                             |
| Mercantile absolutism  | Cabinet and chartered company desk; bullion and treaty tables                        | Treaties, trade, alliances                                                           |
| Liberal capitalism     | Foreign-ministry dashboard; summit briefing; sanctions and trade-impact panel; polls | Statistics, public opinion, institutional memberships                                |
| Central planning       | Bloc council and clearing-account matrix; party line statements                      | Alliances as ideological blocs; clearing balances                                    |
| Post-scarcity / AI era | Treaty and charter editor; AI steward negotiations                                   | Rule design rather than offers                                                       |
| Interstellar           | Delayed correspondence queue; decoding workbench                                     | Latency and uncertainty                                                              |

Common to all: the **bargaining panel** (§11.5), the **recognition matrix** (§11.1), and **"why" traces** for every foreign diplomatic action, bounded by what the player's side could observe (see [UserInterface.md](./UserInterface.md); AI-explanation rules in [ArtificialIntelligence.md](./ArtificialIntelligence.md) §14).

### 11.12 Multiplayer

Player-to-player diplomacy uses the same recognition, protocols and treaties; enforcement is by game mechanics (occupation, reputation), not by mutual promise. Details of timers, simultaneous turns and AI substitution are in [Multiplayer.md](./Multiplayer.md).

## 12. Atrocities and Content Policy

War crimes, massacres, enslavement, deportation, famine-as-weapon and genocide are part of the historical record. The game's stance (project content policy): **atrocities are shown through consequences, never offered as the optimal mechanic.**

| Principle                              | Implementation                                                                                                                                                                                                                                                                 |
| -------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| No "atrocity button" with a bonus      | The player cannot select genocide or massacre as a verb with a benefit. Lens verbs for harsh policies (scorched earth, reprisals, forced resettlement) have _documented costs_ and no efficiency bonus that outweighs them in the model                                        |
| They emerge as **failures of control** | Plunder and massacres arise from hunger, unpaid mercenaries, low discipline, brutalized insurgency cycles, ideology, and unauthorized actions by subordinates beyond command delay. The player can set rules of engagement and discipline; the model shows where control fails |
| Consequences are real and long         | Legitimacy loss (international and domestic), grievance memory with a long half-life, refugee flows, insurgency feedback, sanctions, trials and reparations demands, internal dissent (Culture and Events systems)                                                             |
| Presentation                           | Neutral, factual reports (numbers, places, causes) and historical commentary; no gratuitous visuals; the same "why" trace explains how the situation arose                                                                                                                     |
| Sensitive categories                   | Slavery, colonial extraction and genocide follow the global content policy; economic and cultural aspects are in [Economy.md](./Economy.md) and [CultureAndReligion.md](./CultureAndReligion.md); narrative handling in [EventsAndNarrative.md](./EventsAndNarrative.md)       |
| Era realism without endorsement        | Era norms (e.g., plunder as soldiers' pay, the legal fiction of terra nullius) are _represented as the beliefs of the time_, visible as a contrast with later norms; the game does not treat them as the player's moral baseline                                               |
| AI polities                            | AI follows the same rules; atrocity arises in AI polities by the same causes and leaves the same consequences                                                                                                                                                                  |

## 13. Realism vs. Abstraction

| Abstraction                                                    | Why                                                                                               | Grounding                                                       |
| -------------------------------------------------------------- | ------------------------------------------------------------------------------------------------- | --------------------------------------------------------------- |
| Formations instead of individuals                              | Scale (strategic game over 300,000 years)                                                         | Operational-level models                                        |
| Battles as a cohesion model with Lanchester casualty generator | Computation; transparency; evidence that cohesion breaks decide battles                           | du Picq (1880); Keegan (1976); Biddle (2004); Lanchester (1916) |
| Exhaustion as one scalar `E`                                   | Legibility; the underlying inputs are real quantities (casualties, strain, hardship)              | Weighted sum; a calibration target                              |
| Supply as stock-flow with radius of action                     | Avoid full graph logistics for every wagon                                                        | van Creveld (1977)                                              |
| Recognition levels (6 discrete)                                | UI and rules clarity; the real world is continuous                                                | Fazal (2007); Krasner (1999)                                    |
| International order as a rule-set object                       | Orders are fuzzy in reality (Westphalia as myth)                                                  | Osiander (2001)                                                 |
| Reputation as observer-specific belief                         | Empirical effects of reputation on third parties are contested                                    | Fearon (1994; 1995)                                             |
| Doctrine as a parameter profile                                | Real doctrine is narrative and institutional                                                      | Biddle (2004)                                                   |
| Atrocities modeled as consequences                             | Content policy; also historically accurate that they were policy failures of control and ideology | Project content policy                                          |
| No tactical battlefield view                                   | Scale; the battle report explains causes                                                          | —                                                               |

## 14. Proposed Changes to Existing Docs

- [CoreSimulation.md](./CoreSimulation.md) §3: replace the one-line "abstract Lanchester-type attrition" with a pointer to this document, noting that the primary decider is cohesion/pursuit and Lanchester is the casualty generator.
- [InterRegimeExchange.md](./InterRegimeExchange.md): add a "Recognition" requirement (level ≥ 2) to the Trust requirement of protocols; add a **Blockade** as a flow-cut event; treat the **Raid** protocol as a low-intensity war form handled here.
- [RegimeSystem.md](./RegimeSystem.md) §4: add **War exhaustion** as an explicit input to each lens's agency currency (§9.1) and add "command style" to the Information slot.
- [EraProgression.md](./EraProgression.md): add international orders (§11.6) as era-dependent background systems.

## 15. Open Questions

- How fine should the hex/province granularity for supply be during the Paleolithic eco-region stage?
- Should nuclear exchange end a run for the affected polities, or continue in a post-collapse regime? (Leaning towards the latter, with severe regression.)
- How should the model treat decisive technological asymmetries (e.g., gunpowder vs. no gunpowder in the 16th century) without becoming deterministic? (Current plan: doctrine and disease/logistics effects dominate; small tech edge can be overturned.)
- Calibration targets for exhaustion thresholds per regime (see [EvaluationPlan.md](./EvaluationPlan.md)).
