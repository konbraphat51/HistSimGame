# Space Era and Xenology (Eras 7 and 8)

> Design draft v0.2. Japanese version: [SpaceAndXenology.ja.md](./SpaceAndXenology.ja.md). Overview: [Overview.md](./Overview.md)

This document specifies the Solar era (2050–2300) and the Interstellar era (2300–) summarized in [EraProgression.md](./EraProgression.md) §4–5 and [EraDetails.md](./EraDetails.md) §9. The owner's priority is **realism > immersion > plausibility > entertainment**, so the default ruleset is _physics-first_: no faster-than-light travel, no faster-than-light communication, no stealth in space, and no aliens guaranteed to exist.

## 1. Principles and Fidelity Grades

Every space-era mechanic, technology and datum carries a **fidelity grade** shown in its tooltip and the Why-trace:

| Grade                        | Meaning                                                                  | Examples                                                                              |
| ---------------------------- | ------------------------------------------------------------------------ | ------------------------------------------------------------------------------------- |
| **E** Established            | Physics or measurement that is not in doubt                              | Rocket equation, orbital periods, light-lag, star positions                           |
| **P** Engineering projection | Demonstrated in part; scale-up uncertain                                 | Reusable launch, lunar water mining, closed-loop life support, laser sails            |
| **S** Speculative            | Plausible under known physics, no demonstration                          | Fusion propulsion, generation ships, self-replicating probes, large rotating habitats |
| **F** Fictional ruleset      | Contradicts or lacks support in known physics; only in optional rulesets | Faster-than-light (FTL) travel, instant communication                                 |

Rules: (1) the default ruleset admits grades E, P, S only; (2) every S-grade technology has a **probability-of-feasibility** the scenario can set; (3) F-grade rules are available only as an explicitly named optional ruleset (§10.5) and tag the whole save as "Speculative ruleset" in the Galactic Ledger.

## 2. Launch Economics and Energy

### 2.1 Physical floor and real cost

Reaching low Earth orbit needs about 9.3–10 km/s of delta-v (orbital speed 7.8 km/s plus gravity and drag losses). The specific orbital energy is c. 34 MJ/kg (about 9.4 kWh), worth a few dollars of electricity: **the physical floor is orders of magnitude below today's price; the cost is capital, propellant mass ratio and operations**, not energy. Tsiolkovsky's rocket equation, Δv = vₑ ln(m₀/m_f), with a hydrogen–oxygen exhaust velocity vₑ ≈ 4.4 km/s (Isp ≈ 450 s) implies a mass ratio of about e^(9.4/4.4) ≈ 8.5 for LEO: most of the lift-off mass is propellant, which is why staging and reuse matter (E).

| Vehicle class (historical)            | Approx. cost to LEO per kg (order of magnitude, nominal)                                | Source type                             |
| ------------------------------------- | --------------------------------------------------------------------------------------- | --------------------------------------- |
| Space Shuttle (partly reusable)       | c. 50,000+ USD/kg (adjusted)                                                            | Jones (2018), analytic estimate         |
| Expendable medium launchers           | c. 5,000–20,000 USD/kg                                                                  | Published list prices                   |
| Reusable first stage (Falcon 9 class) | c. 2,000–3,000 USD/kg (list-price basis)                                                | Jones (2018); operator price lists      |
| Fully reusable super-heavy (target)   | c. 100–500 USD/kg as an _aspiration_ (S-grade; not demonstrated at the time of writing) | Operator statements; treat as uncertain |

_Figures are order-of-magnitude, change quickly, and must be refreshed against sources at implementation; the engine stores source and vintage._

### 2.2 Cost model

Cost per kg to orbit **c_L = [C_veh/N_reuse + C_refurb + C_prop + C_ops/f] / m_payload**, where N_reuse is flights per vehicle, f is the annual flight rate (fixed ops costs amortize over rate), and C_prop is the propellant bill (a small share of the price today). Learning follows Wright's law (Wright, 1936; Nagy et al., 2013): **each doubling of cumulative production cuts unit cost by a fixed fraction**, and demand (the launch market) drives flight rate. So price falls with _market volume_, not with calendar year; a world with no demand does not get cheap launch. This is the Era 7 transition driver: **c_L crossing a threshold at which in-space industry has positive return** (soft boundary, §9 of EraDetails).

| Option | Description                                                                                  | Pros                                             | Cons                                          |
| ------ | -------------------------------------------------------------------------------------------- | ------------------------------------------------ | --------------------------------------------- |
| A      | Scripted price curve by year                                                                 | Simple                                           | Not grounded; teleological                    |
| **B**  | Wright-curve driven by cumulative launches and market size, with reuse as a technology field | Emergent; shows real feedback loops; explainable | Needs calibration to 1957–2025 launch history |
| C      | Per-tech fixed cost table                                                                    | Easy balancing                                   | Gamey; ignores demand                         |

**Recommendation: B**, calibrated on the 1957–2025 launch record, with S-grade options (space elevator, launch loop) available as low-probability alternatives. A note: chemical rockets are chosen from physics (energy density of propellants); alternatives like a skyhook or tether only reduce Δv by a fraction and are S-grade.

### 2.3 Energy scale

Solar flux is 1,361 W/m² at 1 AU, c. 590 W/m² at Mars (43 %), c. 50 W/m² at Jupiter: solar power thins by the inverse square, so the outer system relies on fission (the Kilopower KRUSTY test, 2018, demonstrated a few kWe) or fusion (S-grade). Civilization's energy use is tracked on the Kardashev scale, interpolated by Sagan as K = (log₁₀P − 6)/10 with P in watts (Kardashev, 1964). Humanity's c. 2 × 10¹³ W (c. 620 EJ/year) gives K ≈ 0.73; K = 1 corresponds to 10¹⁶ W. It is an **indicator**, not a victory condition: energy capture is one axis of the Galactic Ledger (§17).

## 3. Orbital Mechanics Abstraction

Full N-body simulation is unnecessary and unplayable. The map is a **node-and-edge graph** whose weights are derived from real orbital mechanics.

- **Nodes:** Earth surface, LEO, GEO, Earth–Moon L1/L2, low lunar orbit, Moon surface (poles, nearside, farside), Sun–Earth L1/L2, Mars orbit, Mars surface, Phobos/Deimos, near-Earth asteroid classes, the main belt (Ceres, Vesta, Psyche as named nodes), Jupiter system (Galilean moons), Saturn system (Titan, Enceladus), Venus cloud layer, Mercury, outer bodies; plus Lagrange points and Trojans.
- **Edges:** each edge has **Δv (km/s)** and a **duration (days)**; the transfer is available only in **windows** with period equal to the synodic period T_syn = 1/|1/T₁ − 1/T₂|: Earth–Mars 780 days (c. 26 months), Earth–Venus c. 584 days, Earth–Jupiter c. 399 days (E).
- **Cost curve:** a window yields a minimum-energy (Hohmann-like) transfer; faster transfers cost extra Δv (a convex "porkchop" curve abstracted by a three-parameter function), slower transfers are not available for the same window except with gravity assists. Missing a window delays by T_syn.
- **Propulsion classes:** chemical (Isp 300–450 s, high thrust), nuclear thermal (c. 900 s; S/P grade), electric/ion (Isp 1,500–5,000 s, low thrust; trade longer duration for propellant), fusion (S-grade), sails (no propellant, power-limited). Low thrust turns Δv into **transit-time** cost.
- **Aerobraking and gravity assist** reduce Δv at the cost of time or risk (the Oberth effect favours burns at periapsis). Planetary parking orbits are modelled by node choice.

| Δv ladder (approximate, km/s)  | Value      | Note                                        |
| ------------------------------ | ---------- | ------------------------------------------- |
| Earth surface → LEO            | 9.3–10     | Including losses                            |
| LEO → Earth escape (TLI-like)  | 3.1–3.2    | To the Moon's neighbourhood or heliocentric |
| LEO → low lunar orbit          | c. 4.0     |                                             |
| Moon surface → low lunar orbit | c. 1.9–2.0 | Lunar escape velocity is 2.4 km/s           |
| LEO → Mars transfer injection  | c. 3.6     | Plus c. 0.9 for capture without aerobraking |
| Mars surface → Mars orbit      | c. 4.1     | Martian escape velocity is 5.0 km/s         |
| LEO → Jupiter transfer         | c. 6.3     | With assists much less; Juno took 5 years   |

Typical durations: Earth–Moon 3 days; Earth–Mars 6–9 months (Hohmann c. 8.5 months); Earth–Jupiter 2.7 years Hohmann; Earth–Saturn c. 6 years (Cassini c. 7 years with assists); Earth–Neptune c. 30 years Hohmann. The graph includes **energy-free but slow** options (low-energy transfers through Lagrange-point manifolds) as a time vs. fuel trade.

**Shipping cost principle.** Because propellant requirement grows exponentially with Δv, the cost of moving mass from A to B is c_AB ≈ c_L · e^{Δv_AB/vₑ}/e^{Δv_L/vₑ} in propellant terms; building where mass is cheap in Δv (Moon, asteroids) and shipping only where it must go is the central economic logic of Era 7. **Gravity-well arbitrage:** propellant made on the Moon or asteroids (from water ice) can be worth many times its extraction cost at LEO.

## 4. Resources by Body

| Body                 | Resources and conditions (grade)                                                                                                                                                                                                                                                                                            | Key constraints                                                                                                   |
| -------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------- |
| Moon                 | Regolith c. 40+ % oxygen by mass (extractable by electrolysis/carbothermal, P); water ice in permanently shadowed polar craters (LCROSS 2009 detected water in the plume; Colaprete et al., 2010; E, abundance uncertain); metals (iron, aluminium, titanium); helium-3 in regolith (E as a trace; use as fusion fuel is S) | Dust abrasion; 14-day night (except some polar peaks near-continuous sunlight); 1.3 s light-lag; 1/6 g; radiation |
| Mars                 | CO₂ atmosphere (c. 95 %, 600 Pa surface pressure); subsurface water ice at mid-latitudes (E); perchlorates in soil (toxic); oxygen from CO₂ demonstrated at small scale by MOXIE (2021–23, P); iron oxides                                                                                                                  | 0.38 g; thin atmosphere (no radiation shield); 3–22 min lag; dust storms; 780-day windows                         |
| Near-Earth asteroids | Carbonaceous types hold water and organics (sample-return missions to Ryugu and Bennu, 2020/2023, confirmed hydrated minerals and organics; E); metal-rich types; low gravity makes landing cheap in Δv                                                                                                                     | Long, irregular windows; microgravity mining mechanics are unproven (P/S)                                         |
| Main belt, Ceres     | Water ice and ammonia (Ceres), metals                                                                                                                                                                                                                                                                                       | Lag of 12–30 min; low solar flux; long transits                                                                   |
| Venus                | Cloud layer c. 50 km altitude has c. 1 atm and temperatures of 0–50 °C: floating habitats are conceptually possible (Landis, 2003; S); surface is not usable                                                                                                                                                                | Sulfuric acid; corrosion; no solid ground                                                                         |
| Jupiter system       | Europa, Ganymede, Callisto ice and ocean worlds (E); Jupiter's radiation belts are severe near Io and Europa                                                                                                                                                                                                                | Radiation; 35–52 min lag; planetary-protection constraints on Europa                                              |
| Saturn system        | Titan: hydrocarbon lakes, dense atmosphere; Enceladus: plumes from a subsurface ocean (E)                                                                                                                                                                                                                                   | 67–92 min lag; extreme distance                                                                                   |
| Outer system, Oort   | Ice and volatiles; no solar power; light-lag of hours to days                                                                                                                                                                                                                                                               | Virtually self-contained polities                                                                                 |

**Economics of asteroid mining:** market elasticity matters: platinum-group metals returned to Earth would crash their own price (Lewis, 1996); the realistic first market is **in-space use** (propellant, shielding mass, structural metals) rather than return to Earth. The simulation therefore treats extraction value as a function of the _destination_ market and Δv, not a fixed "resource worth".

**Planetary protection:** contaminating possible habitats (Europa, Enceladus, Mars special regions) is a real constraint under COSPAR policy and Outer Space Treaty Art. IX; the player can violate it, and discovering native microbial life would change xenology (§12) and law.

## 5. Habitats and Life Support

| Habitat type                    | Description                                             | Grade | Key numbers                                                                       |
| ------------------------------- | ------------------------------------------------------- | ----- | --------------------------------------------------------------------------------- |
| Orbital station                 | Micro-g station like the ISS (c. 420 t, c. 400 km)      | E     | Resupply dependent                                                                |
| Surface base (Moon, Mars)       | Buried or regolith-shielded modules                     | P     | Radiation shielding by mass; dust                                                 |
| Lava tubes and caves            | Natural shielded volumes                                | S     | Existence/size of tubes partly inferred                                           |
| Rotating habitat (O'Neill type) | Spin gravity (O'Neill, 1974; Stanford torus study 1975) | S     | Rotation rate conventionally ≤ c. 2 rpm for comfort (uncertain); needs large mass |
| Venus cloud city                | Floating in the temperate cloud layer                   | S     | Acid-resistant materials                                                          |
| Hollowed asteroid / spun rubble | Mass shielding and spin                                 | S     | Structural strength of rubble piles                                               |

**Health and biology.** Radiation: galactic cosmic rays plus solar particle events; the Mars cruise dose measured by the MSL RAD instrument is about 1.8 mSv/day (Zeitlin et al., 2013) and the surface about 0.6 mSv/day, so a 6-month cruise already approaches agency career limits of several hundred mSv. Microgravity causes bone and muscle loss (roughly 1 % bone mineral density per month in weight-bearing sites without countermeasures), fluid shifts and vision changes. **No human has lived long under partial gravity (0.17 g or 0.38 g), and no mammal has completed a multi-generation reproductive cycle off Earth** (E: this is an unknown). The scenario treats the partial-gravity effect as a **parameter with a wide prior**; the first settlements resolve it for the game world.

**Life support model.** Per-person per-day flows are tracked as a mass ledger: oxygen c. 0.84 kg, drinking and food-prep water several kg, dry food c. 0.6 kg, plus hygiene water. The ISS recovers about 90–98 % of its water (reported 98 % in 2023; P) but depends on resupply for food, spares and some gases. A **closure fraction** φ for each loop (air, water, food, waste) determines the resupply need R = (1−φ)·demand; closing food is the hardest (Biosphere 2, 1991–93, lost oxygen to soil microbes and reached severe food limits; E as a cautionary analogue). Failures cascade (a single pump fails → water loop → crop loss), with **maintenance** as an ongoing labour cost: a habitat needs a minimum skilled workforce.

**Governance consequence: "air is a commons and measured".** Life support makes every resource flow visible and quantifiable, naturally favoring **cybernetic planning, quasi-military discipline or strict commons governance** (Ostrom, 1990) in early habitats. This is why colony regimes drift toward planning-like or command-like lenses even when their founders were market-oriented, and why the ledger of "air, water, power" is the primary UI of early colonies (see [UserInterface.md](./UserInterface.md)). Later, once closure and energy are cheap, post-scarcity or market regimes become viable.

**Minimum viable settlements.** Genetic: short-term minimum of a few hundred; for a multi-generation voyage, Smith (2014) estimated c. 14,000–44,000 people. Cultural and industrial: the ratchet (Henrich, 2004) means a colony too small to maintain a technology loses it; the population needed for a self-sufficient industrial base is unknown (order 10⁵–10⁷). The sim models **dependency on the parent** through a technology-maintenance function that depends on effective population, so small colonies stay tethered or regress (this also acts as a plausible limiter on early independence).

## 6. Light-Lag Governance and Colony Charters

### 6.1 Real delay figures (E)

| Link                                   | One-way light time                                         | Governance class         |
| -------------------------------------- | ---------------------------------------------------------- | ------------------------ |
| Earth–Moon                             | 1.28 s                                                     | L0: near-real-time       |
| Earth–Sun                              | 8.3 min                                                    |                          |
| Earth–Mars                             | 3.0–22.3 min (blackout of c. 2 weeks at solar conjunction) | L1: supervised           |
| Earth–Ceres                            | c. 12–30 min                                               | L1/L2                    |
| Earth–Jupiter                          | 35–52 min                                                  | L2: delegated            |
| Earth–Saturn                           | 67–92 min                                                  | L2                       |
| Earth–Neptune                          | c. 4 h                                                     | L2                       |
| Voyager 1 (c. 165 AU, 2026)            | c. 23 h                                                    | L3: charter only         |
| Outer Oort cloud (up to c. 100,000 AU) | up to c. 1.6 years                                         | L3/L4                    |
| Proxima Centauri                       | 4.24 years                                                 | L4: no real-time control |
| Alpha Centauri A/B                     | 4.37 years                                                 | L4                       |
| Barnard's Star, Wolf 359, Sirius       | 6.0, 7.9, 8.6 years                                        | L4                       |
| 50 light years                         | 50 years (round trip 100)                                  | L4                       |

### 6.2 Control model

Define the **responsiveness ratio** ρ = τ_lag / τ_decision, where τ_lag is the round-trip delay and τ_decision is the time within which a typical urgent decision of the colony must be made (air-loop failure: hours; trade pricing: months). **Effective home control share** c = 1/(1+ρ) for that decision class (c → 1 for ρ ≪ 1, c → 0 for ρ ≫ 1). Directives that arrive after the decision window are advisory. Historical analogues: the Council of the Indies governed through viceroys with 2–3 month Atlantic transit and the doctrine _obedezco pero no cumplo_ ("I obey but do not comply"), and the Dutch East India Company's Heren XVII in Amsterdam required 1–2 years for a question and answer with Batavia; both show **delay creates delegated discretion and informal autonomy** (a principal–agent problem; Jensen & Meckling, 1976). The same pattern arises in the engine without special-casing.

### 6.3 Colony charters

A **charter** is a document the home polity writes before departure and can amend only with delay. It contains:

| Clause group          | Content                                                                                                                                                         |
| --------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Legal code            | Clauses across the LegalCode.md domains (property, labour, family, justice, governance), with **default rules** applied if no directive arrives within N months |
| Valuation directives  | What the colony must value (export quotas, research outputs, loyalty payments) and how it should price goods                                                    |
| Protocol permissions  | Which exchange protocols it may open with third parties (e.g., may it trade with a rival?)                                                                      |
| Obligations and debt  | Repayment schedule for the initial investment (indenture analogue), taxation, royalties                                                                         |
| Succession and review | How colonial governors are chosen; review dates (decadal) and the amendment procedure                                                                           |
| Emergency powers      | What the colony may do without consulting (life-support emergencies, defence)                                                                                   |
| Exit clause           | Whether and how the colony may become independent (a negotiated exit is cheaper than a revolt)                                                                  |

Alternatives for governing a colony:

| Option | Description                                                                                                                           | Pros                                                | Cons                                  |
| ------ | ------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------- | ------------------------------------- |
| A      | Player directly controls all colonies (ignoring lag)                                                                                  | Familiar                                            | Violates the core constraint          |
| B      | Player issues orders with delay-queue; colony executes literally                                                                      | Simple                                              | Colonies are puppets; unrealistic     |
| **C**  | Charter + delayed directives; colony AI/subpolity has its own lens, acts on charter, then the colony's own regime vector, then orders | Realistic drift; creates new polities; satisfies P1 | More complexity: needs good UI and AI |

**Recommendation: C.** In multiplayer, colonies may be controlled by another player (the player's descendants), which is the natural way to run a "colony polity" (see [Multiplayer.md](./Multiplayer.md)).

### 6.4 Drift into new regimes

The colony's regime vector **R_c** evolves under three pulls: **charter pull** (toward the home-defined regime, weighted by c and enforcement), **environment pull** (life-support ledger pushes toward planning/commons/command; resource scarcity; small population), and **local interest pull** (the colonists' interests: wages, debts, exit options). In Hirschman's (1970) terms, delay raises the cost of "voice" and makes "exit" cheaper. The colony becomes a **separate polity** when (i) c < c_min for the key decision classes, (ii) the local share of de facto power exceeds the charter's, and (iii) legitimacy flows from local sources (Weber's legitimacy mix) for a number of ticks, following the same hysteresis as lens switching in [RegimeSystem.md](./RegimeSystem.md) §7. Independence can be negotiated (Exit clause), imposed by revolt, or never happen if dependency (maintenance, imports) is high. Dependency and debt are **leverage** in the Hirschman sense: parents can stay influential through supply, not command.

## 7. Space Law

### 7.1 Real law (verify dates and numbers at implementation)

- **Outer Space Treaty (1967)**, in force 10 Oct 1967; more than 110 parties including the US, Russia and China. Art. I: exploration and use free for all states; Art. II: outer space including the Moon and celestial bodies is **not subject to national appropriation by claim of sovereignty, by means of use or occupation, or by any other means**; Art. III: international law and the UN Charter apply; Art. IV: no nuclear weapons or other weapons of mass destruction in orbit, on celestial bodies or in space; Moon and other celestial bodies used exclusively for peaceful purposes (no military bases, tests or manoeuvres there; military personnel for peaceful purposes are allowed); Art. VI: states bear international responsibility for national activities, including by non-governmental entities, which need authorization and continuing supervision; Art. VII: launching state liability; Art. VIII: registry state retains jurisdiction and control over objects and personnel; Art. IX: due regard, avoid harmful contamination, consultation; Art. XII: reciprocal access to stations; Art. XVI: withdrawal on one year's notice. Companion treaties: the Rescue Agreement (1968), the Liability Convention (1972), the Registration Convention (1975).
- **Moon Agreement (1979)**, in force 1984: declares the Moon and its resources the "common heritage of mankind" and foresees an international regime; it has very few parties (c. 17–18), and none of the major spacefaring states.
- **National resource laws:** US Commercial Space Launch Competitiveness Act (2015), Luxembourg (2017), the UAE (2019), Japan (2021) grant rights to resources extracted but not sovereignty over bodies.
- **Artemis Accords (13 Oct 2020):** non-binding political principles signed initially by eight states (Australia, Canada, Italy, Japan, Luxembourg, UAE, UK, US) and by more than 70 states by 2026 (NASA reported 76 at its latest release in this review; check the current count when shipping). They state that extracting space resources does not _per se_ constitute national appropriation (§10) and introduce **"safety zones"** to deconflict activities (§11); also transparency, registration, interoperability, heritage preservation and debris mitigation. China and Russia pursue a separate International Lunar Research Station (ILRS, announced 2021).
- The legal status of private property in resources, sovereignty over safety zones, and mining is **contested**; the game must not claim a single "correct" interpretation.

### 7.2 Law as a game decision

The space-property clause is a central Law decision (see [LegalCode.md](./LegalCode.md)):

| Clause option                                 | Real analogue                                              | Likely effect                                                   |
| --------------------------------------------- | ---------------------------------------------------------- | --------------------------------------------------------------- |
| Res communis (free use, no ownership)         | Outer Space Treaty reading; high seas                      | Tragedy-of-the-commons risk without institutions (Ostrom, 1990) |
| Common heritage with international regime     | Moon Agreement; Seabed Authority (UNCLOS Part XI)          | Benefit sharing; slower investment; leaves out major powers     |
| Resource rights without territory (licensing) | National laws 2015–21; Artemis Accords                     | Investment incentives; contested safety zones; de facto claims  |
| Sovereign claims / treaty withdrawal          | OST Art. XVI; Antarctic claims (frozen by the 1959 treaty) | Legitimacy costs, rival counter-claims, possible war            |
| Corporate charter sovereignty                 | Chartered companies (East India Company)                   | Rapid expansion; accountability and conflict risks              |

**Recommendation:** make "the Artemis-like licensing regime" the **default Era 7 starting law of Western-aligned polities and the commons reading of the Moon Agreement type for others**, but all clauses are player-changeable via the polity's law procedure. De jure vs de facto tension is central: a safety zone that excludes others is legally "not a claim" but practically behaves like one; the engine tracks the **gap** as legitimacy tension. Legal procedure for treaty changes follows each regime's lens.

## 8. Space War Realism

Principles (E/P-grade unless noted):

- **No stealth in the strict sense.** Spacecraft radiate waste heat; infrared sensors detect a 300 K body against a 3 K background from far away. Hiding requires being far or behind a body.
- **Maneuvers are predictable and budgeted.** Orbits are ballistic; a manoeuvring ship spends finite Δv, and its future path is computable. **The reserve of Δv and propellant is the decisive resource**; a ship that has spent its Δv is a target.
- **Closing speeds are km/s**: kinetic energy per kg at 10 km/s is 50 MJ (c. 12 kg of TNT-equivalent per kg), so **kinetic impactors are weapons** and **debris is a weapon** to the attacker as well. Space is not a battlefield of "fleets side by side", it is engagements with long warning, rare contact and high lethality per hit.
- **Debris and the Kessler syndrome** (Kessler & Cour-Palais, 1978): collisions produce more debris, making orbits unusable. Real events: China's 2007 anti-satellite test produced c. 3,000 trackable fragments; Russia's 2021 test produced c. 1,500; India's 2019 test used a low altitude to limit debris. The game models **orbital shell debris density** per altitude band; destroying satellites harms everyone at that altitude (a self-limiting deterrent).
- **High-altitude nuclear detonation:** the 1962 Starfish Prime test (c. 1.4 Mt at 400 km) damaged several satellites through trapped radiation; Art. IV and the 1963 Partial Test Ban Treaty prohibit space detonations; the simulation models the effect with real physics (radiation belts) and the legal/legitimacy cost.
- **Light-lag in command:** Earth–Moon commands are near-real-time; anything beyond is delegated to autonomous or semi-autonomous systems; **autonomous weapons rules** are a law clause.
- **Gravity wells as strategic geography:** high ground is energy, not altitude: holding the Moon makes Earth-orbit resupply cheaper; the choke "points" are the node graph's low-Δv edges and the windows, not literal straits.
- **Planet-scale threats:** redirecting an asteroid is possible but slow (years of lead time) and detectable; treaty and norm enforcement (Art. IV) treat it as a WMD analogue.
- **Cyber and electronic warfare:** jamming, spoofing and cyber attack on ground segments and satellites are the likely first-order space conflicts.
- **Sensible scales:** engagement resolution uses a coarse, deterministic physics layer (positions as functions of time, Δv remaining, sensor range as a function of power and distance via the inverse-square law); decisions are about **who is where, when, with what reserves**, not about twitch combat. Time resolution zooms to hours within an engagement (fine window).

**War aims** in space are mostly economic and legal: deny access, protect assets, secure resource sites, enforce safety zones. Direct conquest of habitats has little value compared with its cost and with the vulnerability of life-support dependencies; the engine reflects this by making habitats **hostages** (a besieged habitat's life-support ledger is its vulnerability).

## 9. Era 7 Bookmarks and Player Decisions

| Date | Setting                                                                    | Why interesting                                                    |
| ---- | -------------------------------------------------------------------------- | ------------------------------------------------------------------ |
| 2050 | Earth-bound world with orbital industry (extrapolated from the 2026 state) | Launch-market maturity; first lunar outposts; fragmented space law |
| 2100 | Lunar and cislunar economy                                                 | Resource claims, mining charters, first long-stay habitats         |
| 2200 | Mars towns, belt mining, orbital cities                                    | Charters in the first lag-governed colonies; first drift           |
| 2300 | Outer-system settlements; first interstellar precursors                    | The transition to Era 8                                            |

All Era 7 bookmarks are **Reference trajectory (not a forecast)** (see [EraDetails.md](./EraDetails.md) §10). Decisions: launch infrastructure investment, who may mine where (law), charters, defence of orbits, colonist selection and training, life-support design, energy (fission/fusion) choices, protocol permissions between regimes (colony ↔ home ↔ rivals), planetary protection.

## 10. Interstellar Travel

### 10.1 Distances and energies

Stars are at distances of 4–100+ light years. For scale: Voyager 1 travels c. 17 km/s (c. 3.6 AU/year) and would need about 75,000 years to reach Proxima. Parker Solar Probe reached c. 190 km/s (0.06 % of c) at solar perihelion in 2024 (E). The kinetic energy of 1 tonne at 0.1 c is c. 4.5 × 10¹⁷ J (about a thousandth of humanity's annual energy use; E), and at 0.2 c, 1 gram carries 1.8 × 10¹² J; relativistic mass-energy cost scales as (γ − 1)mc². Lorentz factors: γ ≈ 1.005 at 0.1 c, 1.15 at 0.5 c, 2.3 at 0.9 c, 7.1 at 0.99 c: **time dilation helps travellers only at very high energy cost**; ship time shrinks, but the home polity and the colony experience coordinate time, which is what governance, interest and legitimacy depend on.

### 10.2 Options

| Mode                        | Speed and duration to Alpha Centauri (4.37 ly)                                                                        | Grade   | Notes                                                                                                                                    |
| --------------------------- | --------------------------------------------------------------------------------------------------------------------- | ------- | ---------------------------------------------------------------------------------------------------------------------------------------- |
| Chemical/ion probes         | 15–50 km/s: 25,000–90,000 yr                                                                                          | E       | Not a colonization option                                                                                                                |
| Nuclear fusion pulse probe  | c. 0.1 c: c. 45–50 yr (Project Daedalus study targeted Barnard's Star, 5.9 ly, 0.12 c, c. 50 yr; Bond & Martin, 1978) | S       | Requires helium-3 or deuterium supply; huge mass; fly-by unless it also carries deceleration propellant                                  |
| Laser-driven light sail     | 0.1–0.2 c, 20–40 yr; gram-scale chips (Forward, 1984; Parkin, 2018)                                                   | S/P     | 100 GW-class beam; deceleration and dust erosion unresolved; **information only or a tiny seeding**; the beam array is a strategic asset |
| Generation ship             | 0.01–0.05 c: c. 90–440 yr (Hein et al., 2012)                                                                         | S       | Population of thousands (Smith, 2014); social stability and culture drift are the central risk                                           |
| Dormancy (cryo/hibernation) | Variable                                                                                                              | S (low) | No demonstrated technology; scenario sets a feasibility probability                                                                      |
| Embryo or seed ships        | Variable                                                                                                              | S (low) | Requires autonomous child-rearing technology                                                                                             |
| Self-replicating probes     | 0.05–0.1 c; exponential spread                                                                                        | S       | Colonization frontier of the galaxy in c. 10⁶–10⁷ yr (Armstrong & Sandberg, 2013; Tipler, 1980); governance and risk problems            |

**Fuel arithmetic (non-relativistic).** m₀/m_f = exp(Δv/vₑ). A 0.1 c cruise with deceleration needs Δv ≈ 0.2 c; with vₑ ≈ 0.03 c (fusion at about 10⁶ s Isp) the mass ratio is e^(6.7) ≈ 800. This is why deceleration is the problem and why many designs are fly-by probes or use magnetic/beam braking (S-grade).

**Recommendation for the default ruleset:** probes first (Era 8 opening, 2300–2400), then slow crewed vessels (generation ships) at 0.01–0.05 c, both explicitly S-grade. Colonies at 4–12 ly are therefore 100–400+ years from the home polity: **L4 governance** (§6). Journey time is the game's long tick (1 month) and is the true reason interstellar play is a "long game".

### 10.3 Decisions

Which star, which mode, how many people, which charter (§6.3), whether the colony may refuse to receive/forward communications, the risk of failure (each voyage has a failure probability the player can see as a range). Arrival is not guaranteed; the player may never hear of the outcome until the signal arrives years later: **uncertainty is real**.

### 10.4 Faster-than-light as optional ruleset (honest labeling)

| Option | Description                                       | Pros                                    | Cons                                                                                           |
| ------ | ------------------------------------------------- | --------------------------------------- | ---------------------------------------------------------------------------------------------- |
| **A**  | No FTL (default)                                  | Realism; light-lag governance works     | Slow; 100-year plans                                                                           |
| B      | FTL only along sparse "lanes" (a preferred frame) | Preserves distances; limits the network | **Fictional (F)**; real-physics FTL contradicts relativity unless a preferred frame is assumed |
| C      | Free FTL travel and communication                 | Fast campaign                           | Removes P2 light-lag; causality paradoxes; hollows the governance design                       |

Physics note: in special relativity, FTL signalling allows causal paradoxes; the Alcubierre metric (Alcubierre, 1994) permits FTL travel in general relativity only with negative energy densities not known to be realizable, and later claims of positive-energy variants are debated; FTL is therefore labelled **F** and nothing in the default ruleset relies on it. **Recommendation:** ship A as default; offer B ("Lane ruleset") as a clearly labelled **Speculative ruleset** whose saves carry a permanent badge and are excluded from realism leaderboards; no C unless requested for sandbox. Lane networks are generic and generated; no existing fictional FTL system is replicated.

## 11. Star Catalog and the Knowledge Layer

- **Real stars within c. 100 light years** (on the order of 10⁴ stars) are loaded from the Gaia DR3 catalogue (c. 1.8 billion sources; Gaia Collaboration et al., 2023) and the Catalogue of Nearby Stars (CNS5; Golovin et al., 2023). Positions at game date t use proper motion and radial velocity: **p(t) = p₀ + μ·t + v_r·t**; over 1,000 years stars shift appreciably (a few light-years' worth for fast movers), so even the star map evolves (E).
- **Exoplanets:** about 6,000 confirmed planets by 2025 (NASA Exoplanet Archive); the nearby real ones (Proxima b with minimum mass c. 1.07 Earth masses, Anglada-Escudé et al., 2016; TRAPPIST-1's seven planets at c. 40 ly, Gillon et al., 2017) are loaded with their uncertainties; unconfirmed candidates are tagged **Candidate**. Habitable-zone bounds follow Kopparapu et al. (2013).
- **Generated filler.** For stars without catalogued planets the generator draws planetary systems from observed occurrence rates (roughly 0.5 habitable-zone rocky planets per Sun-like star, with large uncertainty; Bryson et al., 2021). Generated planets are tagged **Generated (statistical)**; they are ground truth inside the simulation but not visible to the player until observed.
- **Knowledge layer (P3 plausibility):** the player sees only what instruments of their era detect (transit, radial velocity, direct imaging, spectra). Biosignature or atmosphere claims have **evidence levels** and can be wrong (claims such as K2-18b's atmosphere signals have been disputed in the literature, which the game takes as the model for "ambiguous detections"). The distinction between "ground truth" and "belief" is the same as for alien valuation functions (§14).
- **Stellar hazards:** flare stars (Proxima, TRAPPIST-1) can strip atmospheres or irradiate surfaces; K and G stars are friendlier. Stellar properties set habitability, solar-power availability and **long-term** stability.

## 12. SETI, the Fermi Paradox and How Many Aliens

### 12.1 Detection model

SETI began with the proposal to search near 1420 MHz (Cocconi & Morrison, 1959), Project Ozma (1960), the "Wow!" signal (1977) and modern programmes such as Breakthrough Listen (2015). Beyond radio there are optical pulses, infrared excess from large energy users (Dyson, 1960) and atmospheric technosignatures (Tarter, 2001, for the programme overview). The game's detection model is physical: received flux S = EIRP/(4πd²); detection requires S above receiver sensitivity at the signal's bandwidth and integration time; **Earth's own leakage is much weaker than deliberate beacons** (the Arecibo planetary radar's effective power was on the order of 10¹³ W, the strongest deliberate transmission). Intercepting alien leakage from tens of light-years away is hard; deliberate beacons are the realistic early detection. Radio-quiet civilizations (fibre, directed beams) are detectable only by structure. The player chooses **where to point, at what frequency, for how long**, and detection is probabilistic with false positives (the Wow! signal was never repeated).

### 12.2 Drake equation as scenario settings

N = R* · f_p · n_e · f_l · f_i · f_c · L (Drake, 1961). The equation is a **bookkeeping device** with huge uncertainty in the biological terms (f_l, f_i, f_c, L): astronomy has constrained R*, f_p and n_e to be of order unity, while the rest are unconstrained (n=1 for technology on Earth). Sandberg, Drexler & Ord (2018) show that propagating realistic parameter uncertainty yields a **substantial probability that we are alone in the Galaxy** (53–99.6 % in their analysis), which "dissolves" the paradox. The Great Filter idea (Hanson, 1998), the rare-Earth hypothesis (Ward & Brownlee, 2000) and "quiet" vs "loud" expansion models (Hanson et al., 2021) frame the choices. Empirical lower limit: Frank & Sullivan (2016) bound the probability per habitable planet for technological species.

The scenario editor exposes the parameters:

| Parameter                                    | Meaning (scenario setting)                                       | Range offered                                          |
| -------------------------------------------- | ---------------------------------------------------------------- | ------------------------------------------------------ |
| R*, f_p, n_e                                 | Star formation, planets per star, habitable planets              | Observationally constrained (default from Kepler/Gaia) |
| f_l (life arises)                            | Probability life arises on a habitable planet                    | 10⁻¹⁵ … 1 (log-uniform default)                        |
| f_i (intelligence)                           | Probability of intelligence given life                           | 10⁻⁹ … 1                                               |
| f_c (technology/communication)               | Probability of technology given intelligence                     | 10⁻³ … 1                                               |
| L (lifetime of detectable phase)             | Years                                                            | 10² … 10⁹                                              |
| Age offset                                   | Distribution of technology age relative to humanity              | See below                                              |
| Biosphere-only and dead-civilization options | Microbial life; ruins of extinct civilizations (xenoarchaeology) | On/Off                                                 |

Alternatives for how many aliens to place:

| Option | Description                                                                                                          | Honesty                                    | Gameplay                                                         |
| ------ | -------------------------------------------------------------------------------------------------------------------- | ------------------------------------------ | ---------------------------------------------------------------- |
| A      | **Calibrated uncertainty** (default): sample parameters from broad priors; many games have zero aliens within 100 ly | Highest: it mirrors scientific uncertainty | Some runs are a human-only "Great Silence" game; a valid outcome |
| B      | **Conditioned contact premise**: "there are k civilizations within R ly" (labelled a premise, not a claim)           | Honest if labelled                         | Guarantees xenology content                                      |
| C      | **Strict realism preset**: A plus a broad technology-age distribution                                                | Highest                                    | Contact, when it occurs, is with civilizations far older/younger |
| D      | **Empty sky / Rare Earth**: no aliens                                                                                | Honest                                     | Pure human-space game; Galactic Ledger includes only humanity    |

**Recommendation:** A as the default, B as a prominent preset ("Contact scenario") because contact is a core fantasy of Era 8, with the premise displayed in the Ledger and the save. Expected counts follow a Poisson process: λ = n_stars(R) · p_civ, where n_stars(100 ly) ≈ 1.4 × 10⁴ (stellar density c. 0.003 per ly³) and p_civ is the per-star probability of a detectable civilization existing now, p_civ ≈ f_p n_e f_l f_i f_c · (L/T_hab) with T_hab ≈ 10¹⁰ yr. Preset examples (illustrative): "Rare" p_civ = 10⁻⁷ → λ ≈ 0.001; "Sparse" 10⁻⁵ → 0.14; "Neighbourly" 3 × 10⁻⁴ → c. 4.

**Technology-age problem.** Civilizations arise at random times over billions of years, so a contemporaneous peer is unlikely: a realistic contact would be with a far older or far younger civilization. Options: (A) sample the age offset from a broad log-normal (10²–10⁹ yr) — most contacts are asymmetric or irrelevant; (B) condition the age offset to the technology bracket within a few thousand years as a **disclosed premise**. **Recommendation:** B in the Contact scenario (labelled), A in the Strict preset. A very old civilization is modelled as having low population growth, deep time preference and perhaps no interest in contact (consistent with the zoo and interdict hypotheses; Ball, 1973; Fogg, 1987), not as an omnipotent enemy.

## 13. Generating Alien Civilizations

Aliens are **not authored**; they are run through the same engine ([CoreSimulation.md](./CoreSimulation.md)) with **biology and environment parameters** instead of human defaults. Sapient species' ancestry follows a generated history from a pre-civilized state, using the same era logic (foraging → settlement → states). No species or culture of existing fiction is replicated.

| Parameter group        | Examples                                                                                                | Effect in the engine                                                                                                                                                                                                         |
| ---------------------- | ------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Planet and environment | Gravity, atmosphere, temperature, day/year length, ocean/land ratio, star type                          | Carrying capacity, energy availability, which technologies are possible (an aquatic species lacks open-air fire; evidence that fire/combustion is the base of metallurgy on Earth suggests a different tech path; contested) |
| Body and metabolism    | Mass (metabolic rate scales as M^0.75; Kleiber, 1932), lifespan, generation time, reproduction strategy | Population dynamics, lifespans, time preference baselines                                                                                                                                                                    |
| Sociality              | Solitary, pair-bonded, kin groups, eusocial/hive, fission-fusion                                        | Group size, the reciprocity/redistribution/market blend (a hive has no "market" with its own members), conflict patterns                                                                                                     |
| Sensorium              | Vision, sonar, chemical, electric; communication bandwidth                                              | Communication channel, information goods, how to detect signals, protocol compatibility                                                                                                                                      |
| Cognition              | Memory, time preference (δ), individuation, tolerance to deception                                      | Valuation functions, legitimacy mix, "hidden axes" (below)                                                                                                                                                                   |
| Evolutionary history   | Convergence vs contingency parameter (Conway Morris, 2003 vs Gould, 1989)                               | How human-like the outcome is; scenario knob: "high convergence" yields more recognizable regimes                                                                                                                            |

Biochemical assumptions: the default is carbon- and water-based life on rocky or icy bodies (the only example known); exotic biochemistries are S-grade options. **Honest note:** with a sample size of one, parameter ranges are modeller's choices; the simulation is a _thought experiment framework_, not a prediction.

**Alien regime vectors.** A civilization's regime is a point in the same five-component space (allocation mix, ownership mix, despotic/infrastructural power, society power, legitimacy mix; see [RegimeSystem.md](./RegimeSystem.md) §3) with each component reinterpreted by the species' sociality. Plus up to two **hidden alien-specific axes** (per [EraProgression.md](./EraProgression.md) §5):

| Hidden axis              | Description                                                       | Why it matters                                                                                             |
| ------------------------ | ----------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------- |
| Individuation (ι)        | From collective mind/hive (ι → 0) to strongly individual (ι → 1)  | Determines the meaning of property, consent and negotiating "parties"; a hive may treat a colony as a limb |
| Temporal discounting (δ) | Weight on the future; long-lived species can discount very little | Determines willingness to accept in-transit interest, patience in a 20-year dialogue, and risk-taking      |

"Hidden" means **not directly observable**: the player has only a belief distribution (§14). Alien AI ("alien lens") is the same lens machinery: verbs, information, currency, success metrics, crisis deck, tempo, with the hidden axes modifying them.

## 14. Xenology: Research and Protocol Discovery

### 14.1 Belief and uncertainty

For each alien civilization the player holds a **belief state** b = (μ, Σ) over its parameters (regime vector, valuation weights, hidden axes, intentions). Observations update the belief; with independent Gaussian observations the posterior precision is **Σ⁻¹_post = Σ⁻¹_prior + Σᵢ nᵢ/σᵢ²**, so research reduces the variance; a systematic misinterpretation (the Quine problem, below) shifts μ wrongly and is revealed only by surprise. The UI shows confidence bands and the evidence trail, and the alien's actual vector is the hidden truth used by the simulation; the AI never cheats.

### 14.2 Communication stages (pipeline)

```mermaid
flowchart LR
  D["Detection<br/>(signal found)"] --> C["Channel<br/>(medium, bandwidth, modulation)"]
  C --> S["Syntax<br/>(symbols, structure)"]
  S --> G["Semantic grounding<br/>(shared referents)"]
  G --> P["Pragmatics<br/>(turn-taking, conventions)"]
  P --> V["Valuation inference<br/>(what they want)"]
  V --> X["Xeno-protocol<br/>(gateway institution)"]
```

- **Channel:** identify physical modulation, rate and repetition.
- **Syntax and grounding:** mathematics and physics are the proposed common ground: Freudenthal's Lincos (1960) builds a language from arithmetic and logic upward; DeVito and Oehrle (1990) proposed a physics-based alternative. But **meaning requires shared referents**; Quine's indeterminacy of translation (1960) warns that evidence underdetermines meaning, so the game models translation as a set of hypotheses with likelihood, not a code lookup; early messages like the Arecibo message (1974) or the Voyager record (1977) show what humanity chose to say, not what the recipients will understand.
- **Pragmatics:** conversation turns of 2d/c: at 10 light years a 100-message dialogue spans 2,000 years, so interstellar communication is **archival and asynchronous**; messages must be self-explanatory and include redundancy; the tick (1 month) is fine but the session runs in jumps.
- **Valuation inference:** how the other side values goods and obligations; this is what unlocks protocols ([InterRegimeExchange.md](./InterRegimeExchange.md)).

**Communication difficulty** CD ∈ [0,1] is computed from the **overlap of context** (shared physics/maths: high), **sensory-modality mismatch**, **timescale mismatch** (a species with a 1,000-year lifespan versus 70), **individuation mismatch** and **lag**. Expected time to reach a stage scales as T_stage ≈ T₀ · exp(k·CD) / research_rate; progress emerges from research investment (xenology fields: linguistics, xeno-biology, game theory of contact), not from a tech-tree gate.

### 14.3 Protocol discovery

First contact **always starts with gift exchange** ([EraProgression.md](./EraProgression.md) §5; [InterRegimeExchange.md](./InterRegimeExchange.md)), because gift needs no shared unit of account and signals intent. The ladder is: **gift → information swap → clearing-like ledger → market-like exchange** (if the alien system supports it), with each rung requiring greater mutual inference and trust. A **xeno-contact bureau** is the gateway institution. Misreading a gift as tribute (or an offer as a threat) is a modelled failure: the human history of Perry's 1853 expedition, Amerindian–European encounters and Kula exchange (Malinowski, 1922) are used as templates for conflict from mismatched protocols. Contamination and leakage apply: **cultural influence runs both ways** and can drift the human regime vector through contact.

## 15. First-Contact Risk Models

First contact is neither guaranteed hostile nor benign. The scenario analysis of Baum, Haqq-Misra and Domagal-Goldman (2011) considers outcomes from beneficial to harmful depending on the aliens' technology, intentions and our response. The engine does not assign a "good alien" or "evil alien" flag: behaviour follows the alien's lens (resources, δ, ι, regime), and the player-facing risk is **uncertainty about intentions**.

| Risk channel               | Mechanism in the sim                                                                                            | Realism note                                                                                                                                                                |
| -------------------------- | --------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Misinterpretation incident | Translation hypotheses wrong; a gesture is read as threat or tribute                                            | Quine; historical protocol mismatches                                                                                                                                       |
| Information hazard         | A message carries technology or ideas that destabilize the receiving regime (contamination)                     | Technology shock analogues (Era 4–5)                                                                                                                                        |
| Technology gap shock       | Large asymmetries yield dependency or collapse of the weaker side's institutions                                | Historical contact asymmetries; shown through consequences                                                                                                                  |
| Biological contamination   | Incompatible biochemistry makes pathogen exchange unlikely but non-zero for shared-origin hypotheses            | Planetary protection principle; kept low-probability by default                                                                                                             |
| Strategic first strike     | Relativistic projectiles arrive with almost no warning; each side may fear the other's capability and act first | The deterrence dilemma discussed in the SETI literature; the cost of an interstellar attack is huge (energy, c·lag), so rational aggression requires a high expected payoff |
| Deception and signals      | A civilization may mislead others about capability                                                              | Costs and detectability depend on ι and δ                                                                                                                                   |
| Passive risks              | Active transmission (METI) may attract attention; passive listening carries the risk of missing the window      | Whether to transmit is a real policy debate; a law clause (a decision with consequences)                                                                                    |

**Policy tools:** post-detection protocols (the IAA SETI declaration of principles, 1989, rev. 2010) are modelled as an optional **international law clause**: who may reply, whether to verify first, whether to disclose. Different regimes behave differently: an open society leaks the detection, an authoritarian state may suppress it.

The **zoo hypothesis** (Ball, 1973) and the **interdict hypothesis** (Fogg, 1987) are modelled as possible alien policies in the generator (non-contact norms), not as truths.

## 16. Interstellar Trade

Krugman (2010 [1978]) analysed trade between star systems with relativistic motion: the key results are that **interest on goods in transit accrues in the planets' reference frame, not in the traveller's clock** (so time dilation does not help the merchant), and that comparative advantage still holds in principle but is overwhelmed by the in-transit interest for bulk goods. The landed cost grows as P·e^{rT}, with T in planetary time:

| Interest rate | T = 10 yr | T = 50 yr | T = 100 yr |
| ------------- | --------- | --------- | ---------- |
| 3 %           | 1.35×     | 4.5×      | 20×        |
| 5 %           | 1.65×     | 12×       | 148×       |

**Consequences for the design:**

- **Information goods dominate** (designs, science, cultural works, software, genetic databases) since they have no transit mass cost and can be copied at the destination; but they raise **intellectual property and enforcement** problems: a royalty must be collected across decades-long lags, and patents expire in transit; thus **licensing contracts with long maturities and "ledger" settlement** are used (the "interstellar delayed trade" protocol in [InterRegimeExchange.md](./InterRegimeExchange.md)).
- **Physical goods** travel only if value per unit mass is extremely high (rare isotopes, seeds, dense data storage) or for strategic reasons.
- **Discount rates over centuries:** institutions must choose what to assume; Weitzman (1998) argues for declining effective discount rates under uncertainty. Regime fit: a long-lived alien with low δ trades differently from a short-lived human polity.
- **Trade is also a protocol border:** contamination and leakage run through the same channel; the exchange of ideas is the main channel by which a colony's regime and the home's regime converge or diverge.
- **Bilateral clearing across light-years:** imbalances accumulate as a ledger with interest; the larger partner gains leverage over decades (Hirschman, 1945).

## 17. Endgame: The Galactic Ledger

There is no single victory ([Overview.md](./Overview.md) §7). The **Galactic Ledger** evaluates each civilization (human polities, colonies, aliens that exist in the scenario) at set horizons (e.g., 2300, 2500, 3000, 5000, and when a polity ends or the player stops) with:

| Layer             | Indicators                                                                                                                                                                                                                                                                                                                                                            |
| ----------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Own yardstick     | The polity's own lens success metrics (consensus health, regime-specific metrics; see [RegimeSystem.md](./RegimeSystem.md)); for aliens, their lens                                                                                                                                                                                                                   |
| Shared indicators | Sapient population and welfare (health, life expectancy, material well-being); energy capture (Kardashev K); knowledge held and preserved; diversity of regimes and cultures; ecological stewardship; resilience (number of independent habitats/biospheres, as insurance against extinction); mutual understanding (xeno-comprehension level); persistence over time |
| Counterfactual    | Lost civilizations (extinct or collapsed) and a Why-trace of the major turning points                                                                                                                                                                                                                                                                                 |

| Option | Description                                             | Pros                                                     | Cons                                             |
| ------ | ------------------------------------------------------- | -------------------------------------------------------- | ------------------------------------------------ |
| A      | Single scalar score                                     | Simple comparison                                        | Imposes one ideology of value; violates P6       |
| **B**  | **Multi-dimensional profile (radar) plus narrative**    | Honest about trade-offs; supports "different yardsticks" | Harder to rank (acceptable; ranking is optional) |
| C      | Optional multiplayer scoring formula chosen by the room | Competitive play                                         | Only valid inside that scenario                  |

**Recommendation: B**, with C as an optional multiplayer scenario rule. A civilization that never meets aliens, is alone in the galaxy, or is extinct is still evaluated; **silence is an outcome**, and the Ledger states what the scenario premise (Drake settings, FTL ruleset, age offsets) implied. Long-lived outcomes (a persistent regime over millennia, a galaxy-wide network) are rewarded for **persistence and resilience**, not for conquest.

## 18. Realism vs. Abstraction

| Abstraction                                             | Why                                                     | What is kept real                                                                        |
| ------------------------------------------------------- | ------------------------------------------------------- | ---------------------------------------------------------------------------------------- |
| Node graph and Δv-window edges instead of N-body orbits | Playability, scale                                      | Rocket equation, synodic periods, Hohmann-like times, Oberth/assist effects as modifiers |
| Wright-curve launch cost                                | Future costs are uncertain                              | Cumulative-volume feedback, physical floor                                               |
| Control share c = 1/(1+ρ)                               | Simple, explainable function of delay and decision time | Light-lag figures and historical analogues                                               |
| Species and culture generator parameters                | n = 1 for technological life                            | Same engine, labelled as a thought experiment; fidelity grades                           |
| Hidden axes ι and δ                                     | Need a minimal axis set for "alien values"              | Grounded in sociality and life-history literature, not in fiction                        |
| Detection model without full instrument simulation      | Complexity                                              | Inverse-square law, bandwidth and sensitivity trade-offs                                 |
| Optional FTL                                            | Player demand                                           | Labelled **F**, separate ruleset, badge                                                  |
| Contact premise (B) and technology-age conditioning     | A contact game needs contemporaries                     | Disclosed as a premise; default stays calibrated uncertainty                             |

## 19. Proposed Changes to Existing Docs

- [EraProgression.md](./EraProgression.md) §5: replace "Drake-free" implication by an explicit statement that **alien existence is a scenario setting** (Drake parameters) and that the default is calibrated uncertainty, with "contact scenario" as a preset.
- [Overview.md](./Overview.md) §7: mention that the Galactic Ledger is a profile, not a score, and that silence and extinction are valid outcomes.
- [InterRegimeExchange.md](./InterRegimeExchange.md): add the xeno-protocol ladder (gift → information swap → ledger → market) from §14.3 and the in-transit interest table from §16.
- [RegimeSystem.md](./RegimeSystem.md) §6: add a note that early-habitat life-support ledgers bias colony lenses toward planning/commons (§5).

## 20. Open Questions

- How should partial-gravity effects be resolved for gameplay (a single random draw per game vs. discovery by experiment)? Proposal: draw once per game from a wide prior, revealed by the first multi-year settlement.
- Which S-grade technologies should ship at default feasibility (fusion propulsion, generation ships)? Proposal: fusion at moderate probability, cryo/dormancy low.
- Are two hidden alien axes enough? Proposal: ship two (ι, δ), keep the schema open for a third.
- Should the Moon Agreement-type commons be the default for non-Western polities? Proposal: leave Law choices open and track de jure/de facto.
