//! Bilingual static text and the domain/stock vocabularies shared by the legal lab model.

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

/// Number of clause domains.
pub const DOMAIN_COUNT: usize = 5;
/// Number of rungs on every clause ladder.
pub const LEVEL_COUNT: usize = 5;

/// Clause domain (a subset of the 15 domains of LegalCode.md §4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Domain {
    /// Property (PR).
    Property,
    /// Labor and status (LB).
    Labor,
    /// Trade and foreign exchange (TR).
    Trade,
    /// Religion (RL).
    Religion,
    /// Justice and punishment (JU).
    Justice,
}

impl Domain {
    /// All domains in display order.
    pub const ALL: [Domain; DOMAIN_COUNT] = [
        Domain::Property,
        Domain::Labor,
        Domain::Trade,
        Domain::Religion,
        Domain::Justice,
    ];

    /// Position in [`Domain::ALL`].
    pub fn index(self) -> usize {
        self as usize
    }

    /// Domain name.
    pub fn name(self) -> Text {
        match self {
            Domain::Property => Text::new("Property", "財産"),
            Domain::Labor => Text::new("Labor and status", "労働・身分"),
            Domain::Trade => Text::new("Trade and FX", "交易・為替"),
            Domain::Religion => Text::new("Religion", "宗教"),
            Domain::Justice => Text::new("Justice", "司法"),
        }
    }

    /// Short domain name for compact layouts.
    pub fn short_name(self) -> Text {
        match self {
            Domain::Property => Text::new("Property", "財産"),
            Domain::Labor => Text::new("Labor", "労働"),
            Domain::Trade => Text::new("Trade", "交易"),
            Domain::Religion => Text::new("Religion", "宗教"),
            Domain::Justice => Text::new("Justice", "司法"),
        }
    }

    /// Salience weight `ω` of the domain in the tension sum (LegalCode.md §6.3).
    pub fn salience(self) -> f64 {
        match self {
            Domain::Property => 0.9,
            Domain::Labor => 0.8,
            Domain::Trade => 0.6,
            Domain::Religion => 1.0,
            Domain::Justice => 0.9,
        }
    }

    /// The clause ladder, ordered from the most customary or coercive rung to the most formal or liberal one.
    pub fn ladder(self) -> [Text; LEVEL_COUNT] {
        match self {
            Domain::Property => [
                Text::new("Commons", "慣習的共有地"),
                Text::new("Chiefly", "首長の管理"),
                Text::new("Lord/state", "領主・国家"),
                Text::new("Private", "私的所有権"),
                Text::new("Registry mkt", "登記市場"),
            ],
            Domain::Labor => [
                Text::new("Slavery", "奴隷制"),
                Text::new("Serfdom", "農奴制"),
                Text::new("Bonded", "拘束・割当"),
                Text::new("Contract", "自由契約"),
                Text::new("Co-determine", "共同決定"),
            ],
            Domain::Trade => [
                Text::new("Closed", "閉鎖"),
                Text::new("Monopoly", "独占・集散"),
                Text::new("Licensed", "特許港"),
                Text::new("Tariffs", "関税管理"),
                Text::new("Free trade", "自由貿易"),
            ],
            Domain::Religion => [
                Text::new("Compulsory", "国教の強制"),
                Text::new("Established", "公認教会"),
                Text::new("Toleration", "寛容"),
                Text::new("Conscience", "良心の自由"),
                Text::new("Secular", "世俗国家"),
            ],
            Domain::Justice => [
                Text::new("Custom/feud", "慣習・復讐"),
                Text::new("Lord's court", "領主裁判"),
                Text::new("Crown court", "王・党の裁判"),
                Text::new("Written code", "成文法典"),
                Text::new("Court review", "違憲審査"),
            ],
        }
    }
}

/// One of the five agency stocks (RegimeSystem.md, ArchetypeCatalog.md).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stock {
    /// `S_c` coalition support.
    Coalition,
    /// `S_a` administrative attention.
    Attention,
    /// `S_k` credible commitment.
    Commitment,
    /// `S_f` fiscal capacity.
    Fiscal,
    /// `S_l` quasi-voluntary compliance.
    Compliance,
}

impl Stock {
    /// All stocks in display order.
    pub const ALL: [Stock; 5] = [
        Stock::Coalition,
        Stock::Attention,
        Stock::Commitment,
        Stock::Fiscal,
        Stock::Compliance,
    ];

    /// Position in [`Stock::ALL`].
    pub fn index(self) -> usize {
        self as usize
    }

    /// Symbol such as `S_c`.
    pub fn symbol(self) -> &'static str {
        ["S_c", "S_a", "S_k", "S_f", "S_l"][self.index()]
    }

    /// Descriptive name.
    pub fn name(self) -> Text {
        match self {
            Stock::Coalition => Text::new("Coalition support", "連合の支持"),
            Stock::Attention => Text::new("Admin attention", "行政の注意力"),
            Stock::Commitment => Text::new("Commitment", "約束の信頼性"),
            Stock::Fiscal => Text::new("Fiscal capacity", "財政能力"),
            Stock::Compliance => Text::new("Compliance", "準自発的遵守"),
        }
    }
}
