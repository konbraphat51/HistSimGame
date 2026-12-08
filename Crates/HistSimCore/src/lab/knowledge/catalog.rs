//! Static data of the technology lab: knowledge nodes, resources and regime research styles.

/// Physical input that a node may require (hard prerequisite).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Resource {
    Clay,
    Copper,
    Tin,
    Iron,
    Grain,
    Fibre,
    Timber,
    Coast,
    River,
}

impl Resource {
    /// English name.
    pub fn name_en(self) -> &'static str {
        match self {
            Resource::Clay => "clay",
            Resource::Copper => "copper ore",
            Resource::Tin => "tin ore",
            Resource::Iron => "iron ore",
            Resource::Grain => "domesticable grain",
            Resource::Fibre => "plant fibre",
            Resource::Timber => "timber",
            Resource::Coast => "coast",
            Resource::River => "river",
        }
    }

    /// Japanese name.
    pub fn name_ja(self) -> &'static str {
        match self {
            Resource::Clay => "粘土",
            Resource::Copper => "銅鉱石",
            Resource::Tin => "錫鉱石",
            Resource::Iron => "鉄鉱石",
            Resource::Grain => "栽培化できる穀物",
            Resource::Fibre => "植物繊維",
            Resource::Timber => "木材",
            Resource::Coast => "海岸",
            Resource::River => "河川",
        }
    }
}

/// Field of knowledge; regime research styles fit fields differently.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Craft,
    Agriculture,
    Learning,
    Transport,
}

impl Field {
    /// Index into `StyleProfile::fit`.
    pub fn index(self) -> usize {
        self as usize
    }

    /// English name.
    pub fn name_en(self) -> &'static str {
        ["craft", "agriculture", "learning", "transport"][self.index()]
    }

    /// Japanese name.
    pub fn name_ja(self) -> &'static str {
        ["工芸", "農業", "学問", "輸送"][self.index()]
    }
}

/// The four components of knowledge a polity holds per node.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Component {
    Awareness,
    Codified,
    Tacit,
    Embodied,
}

/// Definition of one knowledge node.
#[derive(Clone, Copy, Debug)]
pub struct NodeDef {
    pub name_en: &'static str,
    pub name_ja: &'static str,
    pub field: Field,
    /// Base discovery hazard per step before modifiers.
    pub base_hazard: f64,
    /// Soft prerequisites: (node index, weight); readiness is the product of practice^weight.
    pub soft: &'static [(usize, f64)],
    /// Hard physical prerequisites; discovery and practice are impossible without access.
    pub hard: &'static [Resource],
    /// Carriers needed to maintain the tacit component, before the difficulty factor.
    pub tacit_min: f64,
    /// Raises the carriers needed by (1 + difficulty).
    pub difficulty: f64,
    /// How readily the node can be written down in [0, 1].
    pub codifiability: f64,
    /// How readily the node can be copied by watching in [0, 1].
    pub observability: f64,
}

/// Index of Fire control.
pub const FIRE: usize = 0;
const SAIL: usize = 12;
const CORDAGE: usize = 1;
const POTTERY: usize = 2;
pub const CULTIVATION: usize = 3;
const COPPER: usize = 5;
/// Index of Bronze.
pub const BRONZE: usize = 6;
const IRON: usize = 7;
pub const NUMERALS: usize = 8;
/// Index of Writing (meta-technology: raises codification and literacy).
pub const WRITING: usize = 9;
const CALENDAR: usize = 10;
/// Index of Irrigation.
pub const IRRIGATION: usize = 4;
/// Index of Plough.
pub const PLOUGH: usize = 17;
const MATHEMATICS: usize = 13;
const PAPER: usize = 14;
/// Index of Printing (meta-technology: boosts codified transfer and codification).
pub const PRINTING: usize = 15;

use Field::{Agriculture as Agr, Craft, Learning as Lrn, Transport as Trn};
use Resource::*;

#[allow(clippy::too_many_arguments)]
const fn node(
    name_en: &'static str,
    name_ja: &'static str,
    field: Field,
    base_hazard: f64,
    soft: &'static [(usize, f64)],
    hard: &'static [Resource],
    carriers: (f64, f64),
    transfer: (f64, f64),
) -> NodeDef {
    NodeDef {
        name_en,
        name_ja,
        field,
        base_hazard,
        soft,
        hard,
        tacit_min: carriers.0,
        difficulty: carriers.1,
        codifiability: transfer.0,
        observability: transfer.1,
    }
}

/// All knowledge nodes, in a topological order (prerequisites come first).
pub static NODES: [NodeDef; 18] = [
    node(
        "Fire control",
        "火の制御",
        Craft,
        0.06,
        &[],
        &[],
        (4.0, 0.0),
        (0.2, 0.9),
    ),
    node(
        "Cordage",
        "縄・紐",
        Craft,
        0.05,
        &[(FIRE, 0.2)],
        &[Fibre],
        (5.0, 0.1),
        (0.3, 0.8),
    ),
    node(
        "Pottery",
        "土器",
        Craft,
        0.04,
        &[(FIRE, 0.8)],
        &[Clay],
        (12.0, 0.3),
        (0.4, 0.6),
    ),
    node(
        "Cultivation",
        "栽培",
        Agr,
        0.03,
        &[(CORDAGE, 0.2)],
        &[Grain],
        (30.0, 0.5),
        (0.4, 0.6),
    ),
    node(
        "Irrigation",
        "灌漑",
        Agr,
        0.02,
        &[(CULTIVATION, 0.8), (CORDAGE, 0.2)],
        &[River],
        (50.0, 0.8),
        (0.6, 0.5),
    ),
    node(
        "Copper smelting",
        "銅の製錬",
        Craft,
        0.025,
        &[(FIRE, 0.5), (POTTERY, 0.7)],
        &[Copper],
        (25.0, 0.7),
        (0.3, 0.4),
    ),
    node(
        "Bronze",
        "青銅",
        Craft,
        0.02,
        &[(COPPER, 0.9)],
        &[Copper, Tin],
        (60.0, 1.0),
        (0.4, 0.3),
    ),
    node(
        "Iron",
        "鉄",
        Craft,
        0.015,
        &[(COPPER, 0.8), (FIRE, 0.3)],
        &[Iron],
        (80.0, 1.2),
        (0.4, 0.3),
    ),
    node(
        "Numerals",
        "数字・計数",
        Lrn,
        0.03,
        &[(CULTIVATION, 0.3), (CORDAGE, 0.2)],
        &[],
        (10.0, 0.3),
        (0.7, 0.6),
    ),
    node(
        "Writing",
        "文字",
        Lrn,
        0.015,
        &[(NUMERALS, 0.7), (POTTERY, 0.4)],
        &[],
        (40.0, 1.0),
        (0.9, 0.3),
    ),
    node(
        "Calendar",
        "暦",
        Lrn,
        0.02,
        &[(NUMERALS, 0.6), (CULTIVATION, 0.5)],
        &[],
        (20.0, 0.5),
        (0.8, 0.5),
    ),
    node(
        "Wheel",
        "車輪",
        Trn,
        0.02,
        &[(POTTERY, 0.4), (CORDAGE, 0.3)],
        &[Timber],
        (30.0, 0.6),
        (0.5, 0.8),
    ),
    node(
        "Sail",
        "帆",
        Trn,
        0.02,
        &[(CORDAGE, 0.8)],
        &[Coast, Fibre],
        (40.0, 0.7),
        (0.5, 0.7),
    ),
    node(
        "Mathematics",
        "数学",
        Lrn,
        0.012,
        &[(NUMERALS, 0.8), (WRITING, 0.8)],
        &[],
        (40.0, 1.0),
        (0.9, 0.3),
    ),
    node(
        "Paper",
        "紙",
        Craft,
        0.012,
        &[(WRITING, 0.6), (CORDAGE, 0.5)],
        &[Fibre],
        (50.0, 0.8),
        (0.6, 0.4),
    ),
    node(
        "Printing",
        "印刷",
        Craft,
        0.008,
        &[(PAPER, 0.9), (BRONZE, 0.5)],
        &[],
        (80.0, 1.2),
        (0.8, 0.5),
    ),
    node(
        "Navigation",
        "航海術",
        Trn,
        0.01,
        &[(SAIL, 0.8), (CALENDAR, 0.7), (MATHEMATICS, 0.2)],
        &[Coast],
        (60.0, 1.0),
        (0.7, 0.4),
    ),
    node(
        "Plough",
        "犂",
        Agr,
        0.02,
        &[(CULTIVATION, 0.7), (CORDAGE, 0.3), (IRON, 0.1)],
        &[Timber],
        (40.0, 0.6),
        (0.4, 0.8),
    ),
];

/// Regime research style of a polity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Band,
    Tributary,
    Market,
    Planned,
    Theocratic,
}

/// Multipliers that a research style applies to the knowledge dynamics.
#[derive(Clone, Copy, Debug)]
pub struct StyleProfile {
    pub name_en: &'static str,
    pub name_ja: &'static str,
    /// Institutional fit per field (craft, agriculture, learning, transport).
    pub fit: [f64; 4],
    /// Receptiveness to knowledge from other polities.
    pub openness: f64,
    /// Multiplier on tacit decay (lower is more robust).
    pub decay: f64,
    /// Multiplier on codification.
    pub codify: f64,
    /// Share of the population who are explorers or carriers.
    pub specialization: f64,
}

const fn profile(
    names: (&'static str, &'static str),
    fit: [f64; 4],
    dynamics: (f64, f64, f64, f64),
) -> StyleProfile {
    StyleProfile {
        name_en: names.0,
        name_ja: names.1,
        fit,
        openness: dynamics.0,
        decay: dynamics.1,
        codify: dynamics.2,
        specialization: dynamics.3,
    }
}

/// Profiles in `Style` order.
pub static STYLES: [StyleProfile; 5] = [
    profile(
        ("Band egalitarian", "バンド平等社会"),
        [0.8, 0.9, 0.3, 0.7],
        (0.8, 1.0, 0.1, 0.08),
    ),
    profile(
        ("Tributary", "貢納帝国"),
        [1.0, 1.3, 1.4, 0.9],
        (0.4, 0.7, 1.0, 0.12),
    ),
    profile(
        ("Market", "市場社会"),
        [1.3, 1.0, 0.9, 1.5],
        (1.4, 0.8, 0.8, 0.15),
    ),
    profile(
        ("Planned", "計画体制"),
        [1.2, 0.8, 1.0, 1.0],
        (0.25, 0.6, 1.2, 0.15),
    ),
    profile(
        ("Theocratic", "神権体制"),
        [0.7, 1.0, 1.4, 0.6],
        (0.5, 0.6, 1.5, 0.10),
    ),
];

impl Style {
    /// All styles in cycling order.
    pub const ALL: [Style; 5] = [
        Style::Band,
        Style::Tributary,
        Style::Market,
        Style::Planned,
        Style::Theocratic,
    ];

    /// Profile of this style.
    pub fn profile(self) -> &'static StyleProfile {
        &STYLES[self as usize]
    }

    /// The next style in the cycle.
    pub fn next(self) -> Style {
        Style::ALL[(self as usize + 1) % Style::ALL.len()]
    }
}
