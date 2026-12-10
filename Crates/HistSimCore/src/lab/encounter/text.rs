//! Bilingual static text, valuation classes and capability bands shared by the encounter lab model.

/// A static string in English and Japanese; the UI picks one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Text {
    /// English text.
    pub en: &'static str,
    /// Japanese text.
    pub ja: &'static str,
}

impl Text {
    /// Creates a bilingual text.
    pub const fn new(en: &'static str, ja: &'static str) -> Self {
        Self { en, ja }
    }

    /// Returns the Japanese text if `japanese`, otherwise the English one.
    pub fn get(&self, japanese: bool) -> &'static str {
        if japanese { self.ja } else { self.en }
    }
}

/// Shorthand constructor used by the data tables.
pub(super) const fn t(en: &'static str, ja: &'static str) -> Text {
    Text::new(en, ja)
}

/// Number of valuation classes.
pub const CLASS_COUNT: usize = 6;
/// Highest capability band (C8).
pub const BAND_MAX: u8 = 8;

/// Valuation class of a system (StagesAndSystems.md §8.1): how it values things and what it settles in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Class {
    /// Need and obligation between persons.
    N,
    /// Prestige and rank.
    P,
    /// Administered accounts in kind.
    A,
    /// Rents and protection held by a ruler's network.
    R,
    /// Price.
    M,
    /// A model that must be decoded.
    X,
}

impl Class {
    /// Every class in matrix order.
    pub const ALL: [Class; CLASS_COUNT] =
        [Class::N, Class::P, Class::A, Class::R, Class::M, Class::X];

    /// Position in `ALL`.
    pub fn index(self) -> usize {
        self as usize
    }

    /// One-letter label.
    pub fn letter(self) -> &'static str {
        ["N", "P", "A", "R", "M", "X"][self.index()]
    }

    /// What the class values things by.
    pub fn valuation(self) -> Text {
        match self {
            Class::N => t("need and obligation", "必要と義務"),
            Class::P => t("prestige and rank", "威信と序列"),
            Class::A => t("administered accounts", "管理される勘定"),
            Class::R => t("rents and protection", "地代と保護"),
            Class::M => t("price", "価格"),
            Class::X => t("a model to decode", "解読すべきモデル"),
        }
    }

    /// What the class settles in.
    pub fn settlement(self) -> Text {
        match self {
            Class::N => t("obligations, hospitality, people", "義務、もてなし、人"),
            Class::P => t("status, valuables, marriage", "地位、財宝、婚姻"),
            Class::A => t("ledger entries, quotas", "台帳の記入、ノルマ"),
            Class::R => t("privileges, concessions", "特権、利権、保護"),
            Class::M => t("money, credit", "貨幣、信用"),
            Class::X => t("unknown until decoded", "解読されるまで不明"),
        }
    }
}

/// Typical combination of a capability band (StagesAndSystems.md §3).
pub fn band_text(band: u8) -> Text {
    const BANDS: [Text; 9] = [
        t("foraging, oral, on foot", "採集、口承、徒歩"),
        t("storage, villages, up to 10^4", "貯蔵、村落、〜1万人"),
        t(
            "farming/herding, tokens, early writing",
            "農耕・牧畜、トークン、初期の文字",
        ),
        t(
            "iron, coinage, roads, written law",
            "鉄、貨幣、道路、成文法",
        ),
        t("ocean shipping, print, public debt", "遠洋航海、印刷、公債"),
        t("fossil energy, railways, telegraph", "化石燃料、鉄道、電信"),
        t(
            "electricity, computing, containers",
            "電力、計算機、コンテナ",
        ),
        t(
            "off-world industry, machine inference",
            "宇宙産業、機械推論",
        ),
        t(
            "interstellar reach with light-lag",
            "光遅延つきの恒星間到達",
        ),
    ];
    BANDS[usize::from(band.min(BAND_MAX))]
}
