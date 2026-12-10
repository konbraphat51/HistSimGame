//! Class-by-class exchange matrix (StagesAndSystems.md §8.2): default protocol, upgrading gateway and characteristic failure per pair.

use super::protocols::{GatewayKind, Protocol};
use super::text::{CLASS_COUNT, Class, Text, t};

/// Share of each failure hazard driver (they sum to one).
#[derive(Clone, Copy, Debug)]
pub struct Drivers {
    /// Weight of trade volume relative to the domestic economy.
    pub volume: f64,
    /// Weight of dependency and balance imbalance.
    pub imbalance: f64,
    /// Weight of lost trust.
    pub distrust: f64,
}

/// The characteristic failure of a pair, which sits in both sides' crisis decks.
#[derive(Clone, Copy, Debug)]
pub struct Failure {
    /// Name of the failure.
    pub name: Text,
    /// What drives its yearly hazard.
    pub drivers: Drivers,
    /// Trust lost when it happens.
    pub trust_drop: f64,
    /// Years the channel stays suspended.
    pub suspend_years: u32,
    /// Fiscal loss of the weaker side.
    pub weak_loss: f64,
}

/// One cell of the matrix.
#[derive(Clone, Copy, Debug)]
pub struct MatrixCell {
    /// Default protocol (works at low volume without its gateway).
    pub default: Protocol,
    /// Default protocol as the design table words it.
    pub default_text: Text,
    /// Gateway that upgrades the default protocol, if any.
    pub gateway: Option<GatewayKind>,
    /// Gateway as the design table words it.
    pub gateway_text: Text,
    /// Characteristic failure.
    pub failure: Failure,
}

const fn cell(
    default: Protocol,
    default_text: Text,
    gateway: Option<GatewayKind>,
    gateway_text: Text,
    failure: Text,
    weights: [f64; 3],
    effects: [f64; 3],
) -> MatrixCell {
    MatrixCell {
        default,
        default_text,
        gateway,
        gateway_text,
        failure: Failure {
            name: failure,
            drivers: Drivers {
                volume: weights[0],
                imbalance: weights[1],
                distrust: weights[2],
            },
            trust_drop: effects[0],
            suspend_years: effects[1] as u32,
            weak_loss: effects[2],
        },
    }
}

use GatewayKind as G;
use Protocol as P;

const NONE_TEXT: Text = t("none", "なし");

/// Upper-triangle cells in row-major order: NN NP NA NR NM NX, PP PA PR PM PX, AA AR AM AX, RR RM RX, MM MX.
static CELLS: [MatrixCell; 20] = [
    cell(
        P::Gift,
        t("Gift, marriage alliance", "贈与、婚姻同盟"),
        Some(G::Fairs),
        t("fairs", "市"),
        t("Feud", "抗争"),
        [0.1, 0.2, 0.7],
        [0.30, 3.0, 0.05],
    ),
    cell(
        P::Gift,
        t("Gift read as tribute", "贈与が貢納と読まれる"),
        Some(G::BrokerLineage),
        t("a broker lineage", "仲介する系統"),
        t(
            "The P side claims rank the N side never granted",
            "P側がN側の認めない序列を主張する",
        ),
        [0.1, 0.3, 0.6],
        [0.30, 3.0, 0.05],
    ),
    cell(
        P::SilentTrade,
        t("Silent trade, tribute demanded", "沈黙交易、貢納の要求"),
        Some(G::FrontierMarket),
        t("a frontier market", "辺境市"),
        t(
            "Flight or absorption (Scott, 2009)",
            "逃亡または吸収（Scott, 2009）",
        ),
        [0.5, 0.2, 0.3],
        [0.35, 4.0, 0.15],
    ),
    cell(
        P::ProtectionPayment,
        t("Protection payment, raid", "保護の支払い、略奪"),
        None,
        NONE_TEXT,
        t("Predation", "捕食"),
        [0.4, 0.3, 0.3],
        [0.40, 4.0, 0.20],
    ),
    cell(
        P::PortOfTrade,
        t(
            "Trading post with a made unit of account",
            "作られた計算単位をもつ交易所",
        ),
        Some(G::TradingPost),
        t(
            "company post, credit in goods",
            "会社の交易所、財による信用",
        ),
        t(
            "Debt dependence, resource depletion",
            "負債への依存、資源の枯渇",
        ),
        [0.6, 0.3, 0.1],
        [0.25, 3.0, 0.20],
    ),
    cell(
        P::Gift,
        t("Gift", "贈与"),
        None,
        NONE_TEXT,
        t("Misread intent", "意図の誤読"),
        [0.1, 0.1, 0.8],
        [0.35, 3.0, 0.05],
    ),
    cell(
        P::MarriageAlliance,
        t(
            "Feast and valuables exchange, marriage, hostage",
            "饗宴と財宝の交換、婚姻、人質",
        ),
        None,
        NONE_TEXT,
        t("Status war", "地位をめぐる戦争"),
        [0.1, 0.2, 0.7],
        [0.35, 4.0, 0.10],
    ),
    cell(
        P::Tribute,
        t(
            "Tribute and investiture, protection payment",
            "貢納と冊封、保護の支払い",
        ),
        Some(G::FrontierMarket),
        t("border market", "国境市"),
        t(
            "Raid when gifts stop (Barfield, 1989)",
            "贈り物が止まると略奪（Barfield, 1989）",
        ),
        [0.2, 0.4, 0.4],
        [0.35, 3.0, 0.10],
    ),
    cell(
        P::MilitaryService,
        t("Subsidy for military service", "軍務と引き換えの補助金"),
        None,
        NONE_TEXT,
        t("The hired become the masters", "雇われた者が主人になる"),
        [0.3, 0.3, 0.4],
        [0.30, 4.0, 0.15],
    ),
    cell(
        P::MarketTrade,
        t(
            "Staples for luxuries through chartered towns",
            "特許都市を介した主要産品と贅沢品の交換",
        ),
        Some(G::PortEnclave),
        t("port of trade", "交易港"),
        t(
            "Elite consumption drains bullion",
            "エリートの消費が地金を流出させる",
        ),
        [0.5, 0.4, 0.1],
        [0.20, 3.0, 0.20],
    ),
    cell(
        P::Gift,
        t("Gift", "贈与"),
        None,
        NONE_TEXT,
        t("Rank has no translation", "序列には翻訳がない"),
        [0.1, 0.1, 0.8],
        [0.30, 3.0, 0.05],
    ),
    cell(
        P::BilateralClearing,
        t(
            "Tribute, administered trade, clearing",
            "貢納、管理交易、清算",
        ),
        Some(G::ClearingUnion),
        t("clearing union", "清算同盟"),
        t("Accumulated imbalances", "累積する不均衡"),
        [0.2, 0.7, 0.1],
        [0.25, 3.0, 0.10],
    ),
    cell(
        P::ConcessionJv,
        t(
            "Concession for delivery quotas",
            "納入ノルマと引き換えの利権",
        ),
        Some(G::StateTradingFirm),
        t("state trading firm", "国営貿易会社"),
        t("The agent pockets the difference", "代理人が差額を着服する"),
        [0.3, 0.4, 0.3],
        [0.25, 3.0, 0.10],
    ),
    cell(
        P::PortOfTrade,
        t("Port of trade", "交易港"),
        Some(G::ForeignTradeMonopoly),
        t(
            "foreign-trade monopoly, SEZ, hard-currency shop",
            "外国貿易独占、経済特区、外貨ショップ",
        ),
        t(
            "Smuggling, dual prices, forced opening",
            "密輸、二重価格、強制的な開放",
        ),
        [0.4, 0.4, 0.2],
        [0.30, 4.0, 0.15],
    ),
    cell(
        P::BilateralClearing,
        t("Ledger swap", "台帳の交換"),
        Some(G::XenoBureau),
        t("xeno-bureau", "異星事務局"),
        t("Units do not correspond", "単位が対応しない"),
        [0.2, 0.3, 0.5],
        [0.25, 3.0, 0.05],
    ),
    cell(
        P::ConcessionJv,
        t("Cartel and division of spheres", "カルテルと勢力圏の分割"),
        None,
        NONE_TEXT,
        t("Defection, turf war", "裏切り、縄張り争い"),
        [0.1, 0.3, 0.6],
        [0.35, 4.0, 0.10],
    ),
    cell(
        P::ConcessionJv,
        t("Concession, resource-for-loans", "利権、資源と融資の交換"),
        Some(G::OffshoreIntermediary),
        t("offshore intermediaries", "オフショアの仲介者"),
        t(
            "Capital flight, sanctions, expropriation",
            "資本逃避、制裁、収用",
        ),
        [0.4, 0.3, 0.3],
        [0.30, 4.0, 0.15],
    ),
    cell(
        P::ConcessionJv,
        t("Concession", "利権"),
        None,
        NONE_TEXT,
        t("Unknown", "不明"),
        [0.3, 0.3, 0.4],
        [0.30, 3.0, 0.05],
    ),
    cell(
        P::MarketTrade,
        t("Market trade", "市場交易"),
        Some(G::MonetaryUnion),
        t("monetary or customs union", "通貨同盟・関税同盟"),
        t("Crisis contagion, dependency", "危機の伝染、依存"),
        [0.5, 0.4, 0.1],
        [0.20, 2.0, 0.10],
    ),
    cell(
        P::MarketTrade,
        t("Market after decoding", "解読後の市場"),
        None,
        t("exchange of price information", "価格情報の交換"),
        t(
            "Arbitrage by the better modeler",
            "より優れたモデラーによる裁定取引",
        ),
        [0.3, 0.2, 0.5],
        [0.25, 3.0, 0.15],
    ),
];

/// Row-major index of the upper-triangle cell for sorted class indices `lo <= hi`, excluding X×X.
fn triangle_index(lo: usize, hi: usize) -> usize {
    // Cells before row `lo`: sum over earlier rows of (CLASS_COUNT - row).
    let before: usize = (0..lo).map(|row| CLASS_COUNT - row).sum();
    before + (hi - lo)
}

/// Looks up the matrix cell of two classes; symmetric, and `None` for X×X (not designed: no player locus).
pub fn lookup(a: Class, b: Class) -> Option<&'static MatrixCell> {
    let (lo, hi) = if a.index() <= b.index() {
        (a.index(), b.index())
    } else {
        (b.index(), a.index())
    };
    if lo == Class::X.index() && hi == Class::X.index() {
        return None;
    }
    CELLS.get(triangle_index(lo, hi))
}
