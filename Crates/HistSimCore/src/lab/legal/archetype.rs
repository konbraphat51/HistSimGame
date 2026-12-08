//! Archetype data of the legal lab: starting law, stock bases and the law-change procedure (LegalCode.md §9.2).

use super::text::{DOMAIN_COUNT, Text};

/// Resources one procedure stage consumes, as fractions of the stock range.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cost {
    /// Coalition support `S_c`.
    pub coalition: f64,
    /// Administrative attention `S_a`.
    pub attention: f64,
    /// Credible commitment `S_k`.
    pub commitment: f64,
    /// Fiscal capacity `S_f`.
    pub fiscal: f64,
    /// Quasi-voluntary compliance `S_l`.
    pub compliance: f64,
}

impl Cost {
    /// Returns the amounts in stock order `[c, a, k, f, l]`.
    pub fn as_array(&self) -> [f64; 5] {
        [
            self.coalition,
            self.attention,
            self.commitment,
            self.fiscal,
            self.compliance,
        ]
    }

    /// Returns the cost scaled by `factor`.
    pub fn scaled(&self, factor: f64) -> Cost {
        let [c, a, k, f, l] = self.as_array();
        Cost {
            coalition: c * factor,
            attention: a * factor,
            commitment: k * factor,
            fiscal: f * factor,
            compliance: l * factor,
        }
    }
}

/// A group whose agreement a procedure stage needs (a veto player or voting bloc).
#[derive(Clone, Debug)]
pub struct Player {
    /// Display name.
    pub name: Text,
    /// Preferred ladder position per domain.
    pub ideal: [f64; DOMAIN_COUNT],
    /// How much the player cares about each domain (0..1).
    pub salience: [f64; DOMAIN_COUNT],
    /// Seat share, used by majority stages.
    pub seat: f64,
    /// Switching cost of leaving the status quo; negative for a rubber stamp.
    pub inertia: f64,
}

/// How a stage combines its players.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StageMode {
    /// Every player must assent (veto-player model; no players means a formality).
    Veto,
    /// The seat-weighted support must exceed one half.
    Majority,
}

/// One stage of the law-change pipeline.
#[derive(Clone, Debug)]
pub struct Stage {
    /// Stage name.
    pub name: Text,
    /// Cost paid at every attempt.
    pub cost: Cost,
    /// Seasons that pass before the stage is decided.
    pub duration: u32,
    /// Decision rule.
    pub mode: StageMode,
    /// Players consulted at this stage.
    pub players: Vec<Player>,
}

/// Polities the lab can play (a subset of ArchetypeCatalog.md).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Archetype {
    /// Pre-writing band or chiefdom ruled by custom.
    Customary,
    /// Feudal monarchy: assent of the great vassals.
    Feudal,
    /// Theocracy: clerical council.
    Theocracy,
    /// Liberal parliamentary democracy: bill, chambers, court.
    Parliamentary,
    /// One-party planned state: politburo, plenum, congress, cadres.
    OneParty,
}

/// Static description of an archetype.
#[derive(Clone, Debug)]
pub struct ArchetypeSpec {
    /// Archetype name.
    pub name: Text,
    /// One-line description of how law is made.
    pub blurb: Text,
    /// Whether law can be written and enacted at all.
    pub writing: bool,
    /// Infrastructural power: reach of the state into society (0..1).
    pub infra: f64,
    /// Fidelity of local agents (vassals' officials, cadres) to central law (0..1).
    pub loyalty: f64,
    /// Share of the de jure/de facto gap hidden from the ruler's reports (lens information mode).
    pub reporting_bias: f64,
    /// Equilibrium of each stock `[c, a, k, f, l]` when tension is zero.
    pub stock_base: [f64; 5],
    /// De jure ladder position per domain (ignored for customary polities).
    pub jure: [usize; DOMAIN_COUNT],
    /// Population norm per domain (ladder position).
    pub norm: [f64; DOMAIN_COUNT],
    /// The law-change pipeline.
    pub stages: Vec<Stage>,
}

impl Archetype {
    /// All archetypes in cycling order.
    pub const ALL: [Archetype; 5] = [
        Archetype::Customary,
        Archetype::Feudal,
        Archetype::Theocracy,
        Archetype::Parliamentary,
        Archetype::OneParty,
    ];

    /// Returns the next archetype, wrapping around.
    pub fn next(self) -> Archetype {
        Archetype::ALL[(self as usize + 1) % Archetype::ALL.len()]
    }

    /// Builds the archetype's description.
    pub fn spec(self) -> ArchetypeSpec {
        match self {
            Archetype::Customary => customary(),
            Archetype::Feudal => feudal(),
            Archetype::Theocracy => theocracy(),
            Archetype::Parliamentary => parliamentary(),
            Archetype::OneParty => one_party(),
        }
    }
}

fn player(
    name: Text,
    ideal: [f64; DOMAIN_COUNT],
    salience: [f64; DOMAIN_COUNT],
    seat: f64,
    inertia: f64,
) -> Player {
    Player {
        name,
        ideal,
        salience,
        seat,
        inertia,
    }
}

fn cost(c: f64, a: f64, k: f64, f: f64, l: f64) -> Cost {
    Cost {
        coalition: c,
        attention: a,
        commitment: k,
        fiscal: f,
        compliance: l,
    }
}

fn stage(name: Text, cost: Cost, duration: u32, mode: StageMode, players: Vec<Player>) -> Stage {
    Stage {
        name,
        cost,
        duration,
        mode,
        players,
    }
}

fn customary() -> ArchetypeSpec {
    ArchetypeSpec {
        name: Text::new("Customary band (pre-writing)", "慣習社会（文字以前）"),
        blurb: Text::new(
            "Law is custom held in memory; nothing can be enacted, practice drifts with culture.",
            "法は記憶された慣習。制定はできず、実践が文化とともに漂う。",
        ),
        writing: false,
        infra: 0.10,
        loyalty: 1.0,
        reporting_bias: 0.0,
        stock_base: [0.70, 0.20, 0.50, 0.10, 0.80],
        jure: [0; DOMAIN_COUNT],
        norm: [0.8, 0.6, 0.3, 0.2, 0.3],
        stages: Vec::new(),
    }
}

fn feudal() -> ArchetypeSpec {
    let vassals = vec![
        player(
            Text::new("Duke Hugh (great lord)", "ユーグ公（大諸侯）"),
            [2.0, 1.0, 1.5, 1.0, 1.0],
            [0.8, 0.9, 0.4, 0.3, 0.6],
            0.25,
            0.1,
        ),
        player(
            Text::new("Count Odo (landed magnate)", "オド伯（大土地領主）"),
            [2.0, 1.0, 1.0, 1.0, 1.0],
            [0.9, 1.0, 0.3, 0.2, 0.7],
            0.25,
            0.1,
        ),
        player(
            Text::new("Bishop Anselm (church)", "アンセルム司教（教会）"),
            [2.0, 2.0, 1.0, 1.0, 1.5],
            [0.6, 0.4, 0.2, 1.0, 0.8],
            0.25,
            0.1,
        ),
        player(
            Text::new("Town burghers", "都市の市民"),
            [3.0, 2.0, 3.0, 2.0, 2.5],
            [0.5, 0.4, 0.8, 0.3, 0.5],
            0.25,
            0.1,
        ),
    ];
    ArchetypeSpec {
        name: Text::new("Feudal monarchy", "封建王政"),
        blurb: Text::new(
            "The king needs the assent of the great vassals, who bargain; charters bind the crown.",
            "王は大諸侯の同意を要し、諸侯は取引する。憲章は王をも拘束する。",
        ),
        writing: true,
        infra: 0.35,
        loyalty: 0.60,
        reporting_bias: 0.30,
        stock_base: [0.50, 0.40, 0.50, 0.35, 0.55],
        jure: [2, 1, 1, 1, 1],
        norm: [2.0, 1.3, 1.5, 1.0, 1.3],
        stages: vec![
            stage(
                Text::new("Summon the court", "宮廷の招集"),
                cost(0.03, 0.06, 0.0, 0.0, 0.0),
                1,
                StageMode::Veto,
                Vec::new(),
            ),
            stage(
                Text::new("Assent of the great vassals", "大諸侯の同意"),
                cost(0.12, 0.0, 0.06, 0.0, 0.0),
                2,
                StageMode::Veto,
                vassals,
            ),
            stage(
                Text::new("Charter sealed", "憲章の捺印"),
                cost(0.0, 0.0, 0.08, 0.0, 0.0),
                1,
                StageMode::Veto,
                Vec::new(),
            ),
        ],
    }
}

fn theocracy() -> ArchetypeSpec {
    ArchetypeSpec {
        name: Text::new("Theocracy", "神権政治"),
        blurb: Text::new(
            "Doctrine decides: jurists study, the clerical council rules, promulgation is a rite.",
            "教義が決める。法学者の検討、聖職者会議の裁定、儀礼による公布。",
        ),
        writing: true,
        infra: 0.45,
        loyalty: 0.70,
        reporting_bias: 0.20,
        stock_base: [0.60, 0.50, 0.55, 0.40, 0.70],
        jure: [2, 1, 1, 0, 1],
        norm: [2.2, 1.3, 1.5, 0.4, 1.2],
        stages: vec![
            stage(
                Text::new("Doctrinal study", "教義の検討"),
                cost(0.0, 0.10, 0.0, 0.0, 0.04),
                2,
                StageMode::Veto,
                vec![player(
                    Text::new("Jurists (ulama)", "法学者団"),
                    [2.0, 1.5, 2.0, 0.5, 2.0],
                    [0.4, 0.4, 0.3, 0.9, 0.9],
                    1.0,
                    0.1,
                )],
            ),
            stage(
                Text::new("Council of the clergy", "聖職者会議"),
                cost(0.10, 0.0, 0.0, 0.0, 0.06),
                2,
                StageMode::Veto,
                vec![
                    player(
                        Text::new("High priest", "大神官"),
                        [2.0, 1.0, 1.0, 0.0, 1.0],
                        [0.5, 0.5, 0.4, 1.0, 0.8],
                        0.34,
                        0.1,
                    ),
                    player(
                        Text::new("Provincial bishops", "地方司教団"),
                        [2.0, 1.5, 1.5, 0.5, 1.5],
                        [0.6, 0.5, 0.3, 0.8, 0.6],
                        0.33,
                        0.1,
                    ),
                    player(
                        Text::new("Temple donors (merchants)", "寺院の寄進者（商人）"),
                        [2.5, 2.0, 3.0, 1.0, 2.0],
                        [0.6, 0.4, 0.8, 0.3, 0.4],
                        0.33,
                        0.1,
                    ),
                ],
            ),
            stage(
                Text::new("Promulgation by rite", "儀礼による公布"),
                cost(0.0, 0.0, 0.0, 0.0, 0.06),
                1,
                StageMode::Veto,
                Vec::new(),
            ),
        ],
    }
}

fn parliamentary() -> ArchetypeSpec {
    ArchetypeSpec {
        name: Text::new("Parliamentary liberal state", "議会制自由主義国家"),
        blurb: Text::new(
            "Cabinet bill, committee, two chambers counted by seats, then judicial review.",
            "内閣提出法案、委員会、議席で数える二院、そして違憲審査。",
        ),
        writing: true,
        infra: 0.80,
        loyalty: 0.85,
        reporting_bias: 0.0,
        stock_base: [0.50, 0.80, 0.65, 0.70, 0.70],
        jure: [3, 3, 3, 3, 4],
        norm: [3.2, 3.0, 3.3, 3.2, 3.6],
        stages: vec![
            stage(
                Text::new("Cabinet drafts the bill", "内閣が法案を起草"),
                cost(0.0, 0.10, 0.0, 0.04, 0.0),
                1,
                StageMode::Veto,
                vec![player(
                    Text::new("Treasury", "財務省"),
                    [3.5, 3.0, 3.5, 3.0, 3.5],
                    [0.4, 0.3, 0.5, 0.1, 0.3],
                    1.0,
                    0.1,
                )],
            ),
            stage(
                Text::new("Committee", "委員会"),
                cost(0.06, 0.06, 0.0, 0.0, 0.0),
                2,
                StageMode::Veto,
                vec![
                    player(
                        Text::new("Committee chair (Liberal)", "委員長（自由党）"),
                        [4.0, 3.0, 4.0, 3.0, 4.0],
                        [0.5, 0.3, 0.6, 0.4, 0.5],
                        0.5,
                        0.1,
                    ),
                    player(
                        Text::new("Opposition whip", "野党の院内幹事"),
                        [3.0, 3.5, 2.5, 2.0, 3.5],
                        [0.5, 0.7, 0.6, 0.5, 0.5],
                        0.5,
                        0.1,
                    ),
                ],
            ),
            stage(
                Text::new("Lower house vote", "下院採決"),
                cost(0.10, 0.0, 0.0, 0.06, 0.0),
                2,
                StageMode::Majority,
                vec![
                    player(
                        Text::new("Liberals (34%)", "自由党（34%）"),
                        [4.0, 3.0, 4.0, 3.5, 4.0],
                        [0.7, 0.4, 0.8, 0.5, 0.6],
                        0.34,
                        0.1,
                    ),
                    player(
                        Text::new("Conservatives (30%)", "保守党（30%）"),
                        [3.0, 3.0, 2.5, 1.5, 3.0],
                        [0.8, 0.5, 0.7, 0.9, 0.7],
                        0.30,
                        0.1,
                    ),
                    player(
                        Text::new("Labour (26%)", "労働党（26%）"),
                        [2.5, 4.0, 2.5, 3.5, 3.5],
                        [0.6, 0.9, 0.5, 0.4, 0.6],
                        0.26,
                        0.1,
                    ),
                    player(
                        Text::new("Agrarians (10%)", "農民党（10%）"),
                        [2.0, 2.0, 2.0, 2.0, 2.5],
                        [0.9, 0.5, 0.8, 0.6, 0.4],
                        0.10,
                        0.1,
                    ),
                ],
            ),
            stage(
                Text::new("Upper house vote", "上院採決"),
                cost(0.08, 0.0, 0.0, 0.04, 0.0),
                2,
                StageMode::Majority,
                vec![
                    player(
                        Text::new("Landed peers (55%)", "地主貴族（55%）"),
                        [2.5, 2.5, 2.5, 2.0, 3.0],
                        [0.9, 0.6, 0.6, 0.8, 0.7],
                        0.55,
                        0.1,
                    ),
                    player(
                        Text::new("Regional senators (45%)", "地方議員（45%）"),
                        [3.5, 3.0, 3.5, 3.0, 3.5],
                        [0.5, 0.5, 0.6, 0.5, 0.5],
                        0.45,
                        0.1,
                    ),
                ],
            ),
            stage(
                Text::new("Judicial review", "違憲審査"),
                cost(0.0, 0.0, 0.05, 0.0, 0.0),
                1,
                StageMode::Veto,
                vec![player(
                    Text::new("Constitutional court", "憲法裁判所"),
                    [3.5, 3.0, 3.5, 3.5, 4.0],
                    [0.3, 0.3, 0.3, 0.6, 0.9],
                    1.0,
                    0.3,
                )],
            ),
        ],
    }
}

fn one_party() -> ArchetypeSpec {
    ArchetypeSpec {
        name: Text::new("One-party planned state", "一党制計画国家"),
        blurb: Text::new(
            "Politburo factions decide, plenum and congress stamp; local cadres decide what is enforced.",
            "政治局の派閥が決め、総会と党大会は追認。何を執行するかは現場の幹部が決める。",
        ),
        writing: true,
        infra: 0.65,
        loyalty: 0.50,
        reporting_bias: 0.60,
        stock_base: [0.60, 0.70, 0.40, 0.60, 0.45],
        jure: [2, 2, 1, 4, 2],
        norm: [2.2, 2.2, 1.6, 3.2, 2.2],
        stages: vec![
            stage(
                Text::new("Politburo factions", "政治局の派閥調整"),
                cost(0.10, 0.06, 0.0, 0.0, 0.0),
                1,
                StageMode::Veto,
                vec![
                    player(
                        Text::new("Hardliners", "強硬派"),
                        [2.0, 2.0, 1.0, 4.0, 2.0],
                        [0.9, 0.6, 0.8, 0.7, 0.6],
                        0.34,
                        0.1,
                    ),
                    player(
                        Text::new("Planners", "計画官僚"),
                        [2.0, 2.0, 1.0, 3.5, 2.0],
                        [0.8, 0.5, 0.9, 0.3, 0.5],
                        0.33,
                        0.1,
                    ),
                    player(
                        Text::new("Reformers", "改革派"),
                        [3.0, 3.0, 3.0, 3.0, 3.0],
                        [0.5, 0.7, 0.8, 0.4, 0.6],
                        0.33,
                        0.1,
                    ),
                ],
            ),
            stage(
                Text::new("Central committee plenum", "中央委員会総会"),
                cost(0.08, 0.06, 0.0, 0.0, 0.0),
                1,
                StageMode::Majority,
                vec![
                    player(
                        Text::new("Apparatchiks (60%)", "党官僚（60%）"),
                        [2.0, 2.0, 1.5, 4.0, 2.0],
                        [0.6, 0.6, 0.6, 0.5, 0.5],
                        0.60,
                        0.1,
                    ),
                    player(
                        Text::new("Technocrats (25%)", "テクノクラート（25%）"),
                        [3.0, 3.0, 3.0, 3.5, 3.0],
                        [0.5, 0.6, 0.7, 0.3, 0.5],
                        0.25,
                        0.1,
                    ),
                    player(
                        Text::new("Provincial secretaries (15%)", "省党書記（15%）"),
                        [2.5, 2.0, 2.0, 3.5, 2.0],
                        [0.7, 0.5, 0.6, 0.4, 0.6],
                        0.15,
                        0.1,
                    ),
                ],
            ),
            stage(
                Text::new("Party congress (stamp)", "党大会（追認）"),
                cost(0.03, 0.0, 0.0, 0.0, 0.0),
                2,
                StageMode::Veto,
                vec![player(
                    Text::new("Congress delegates", "党大会代議員"),
                    [2.0, 2.0, 1.5, 3.5, 2.0],
                    [0.2, 0.2, 0.2, 0.2, 0.2],
                    1.0,
                    -1.2,
                )],
            ),
        ],
    }
}
