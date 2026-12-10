//! Exchange protocols (InterRegimeExchange.md §5, StagesAndSystems.md §8.3) and gateway institutions with their parameters.
//!
//! All numbers are illustrative: "Low/Medium/High" of the design tables mapped to fixed values below.

use super::text::{CLASS_COUNT, Class, Text, t};

/// Annual flow as a share of the smaller economy: "very low".
const VOL_VLOW: f64 = 0.015;
/// Annual flow share: "low".
const VOL_LOW: f64 = 0.04;
/// Annual flow share: "medium".
const VOL_MED: f64 = 0.10;
/// Annual flow share: "high" (InterRegimeExchange.md §5 volume column).
const VOL_HIGH: f64 = 0.30;
/// Contamination coefficient κ: "low".
const K_LOW: f64 = 0.012;
/// Contamination coefficient κ: "medium".
const K_MED: f64 = 0.03;
/// Contamination coefficient κ: "high".
const K_HIGH: f64 = 0.06;

/// Gateway institution that lets a system speak a protocol it cannot speak natively (InterRegimeExchange.md §3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum GatewayKind {
    /// Seasonal fairs.
    Fairs,
    /// A broker lineage between unlike peoples.
    BrokerLineage,
    /// A frontier or border market.
    FrontierMarket,
    /// A company trading post with a made unit of account.
    TradingPost,
    /// A state trading firm.
    StateTradingFirm,
    /// A foreign-trade monopoly.
    ForeignTradeMonopoly,
    /// A special economic zone.
    SpecialEconomicZone,
    /// A hard-currency shop.
    HardCurrencyShop,
    /// Offshore intermediaries.
    OffshoreIntermediary,
    /// A monetary or customs union.
    MonetaryUnion,
    /// A clearing union.
    ClearingUnion,
    /// A xeno-contact bureau.
    XenoBureau,
    /// An administered port-of-trade enclave.
    PortEnclave,
    /// An embassy.
    Embassy,
    /// A prophet or mediator.
    Mediator,
    /// Chartered towns.
    CharteredTown,
    /// A trade office.
    TradeOffice,
}

/// Static parameters of a gateway institution.
#[derive(Clone, Copy, Debug)]
pub struct GatewaySpec {
    /// Name.
    pub name: Text,
    /// Fiscal cost of building it (fraction of a full treasury).
    pub cost: f64,
    /// Quarantine `q_gateway` against regime contamination (InterRegimeExchange.md §4).
    pub quarantine: f64,
}

impl GatewayKind {
    /// Every gateway.
    pub const ALL: [GatewayKind; 17] = [
        GatewayKind::Fairs,
        GatewayKind::BrokerLineage,
        GatewayKind::FrontierMarket,
        GatewayKind::TradingPost,
        GatewayKind::StateTradingFirm,
        GatewayKind::ForeignTradeMonopoly,
        GatewayKind::SpecialEconomicZone,
        GatewayKind::HardCurrencyShop,
        GatewayKind::OffshoreIntermediary,
        GatewayKind::MonetaryUnion,
        GatewayKind::ClearingUnion,
        GatewayKind::XenoBureau,
        GatewayKind::PortEnclave,
        GatewayKind::Embassy,
        GatewayKind::Mediator,
        GatewayKind::CharteredTown,
        GatewayKind::TradeOffice,
    ];

    /// Parameters of this gateway.
    pub fn spec(self) -> GatewaySpec {
        let (name, cost, quarantine) = match self {
            GatewayKind::Fairs => (t("fairs", "市"), 0.08, 0.40),
            GatewayKind::BrokerLineage => (t("broker lineage", "仲介する系統"), 0.10, 0.50),
            GatewayKind::FrontierMarket => (t("frontier market", "辺境市"), 0.12, 0.55),
            GatewayKind::TradingPost => (t("company trading post", "会社の交易所"), 0.15, 0.60),
            GatewayKind::StateTradingFirm => (t("state trading firm", "国営貿易会社"), 0.20, 0.50),
            GatewayKind::ForeignTradeMonopoly => {
                (t("foreign-trade monopoly", "外国貿易独占"), 0.30, 0.75)
            }
            GatewayKind::SpecialEconomicZone => {
                (t("special economic zone", "経済特区"), 0.30, 0.45)
            }
            GatewayKind::HardCurrencyShop => (t("hard-currency shop", "外貨ショップ"), 0.15, 0.40),
            GatewayKind::OffshoreIntermediary => (
                t("offshore intermediaries", "オフショアの仲介者"),
                0.25,
                0.20,
            ),
            GatewayKind::MonetaryUnion => (
                t("monetary or customs union", "通貨同盟・関税同盟"),
                0.40,
                0.00,
            ),
            GatewayKind::ClearingUnion => (t("clearing union", "清算同盟"), 0.35, 0.50),
            GatewayKind::XenoBureau => (t("xeno-contact bureau", "異星事務局"), 0.30, 0.60),
            GatewayKind::PortEnclave => (t("port-of-trade enclave", "交易港の飛び地"), 0.20, 0.80),
            GatewayKind::Embassy => (t("embassy", "大使館"), 0.10, 0.30),
            GatewayKind::Mediator => (t("prophet or mediator", "預言者・調停者"), 0.08, 0.30),
            GatewayKind::CharteredTown => (t("chartered towns", "特許都市"), 0.15, 0.50),
            GatewayKind::TradeOffice => (t("trade office", "交易事務所"), 0.10, 0.40),
        };
        GatewaySpec {
            name,
            cost,
            quarantine,
        }
    }
}

/// How a system can speak a protocol.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    /// Natively (✓).
    Native,
    /// Only through a gateway institution it must build first (G).
    Gateway(GatewayKind),
    /// Not at all (–).
    Unavailable,
}

/// Medium of exchange of a protocol (StagesAndSystems.md §8.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Medium {
    /// Goods.
    Goods,
    /// People.
    People,
    /// Security.
    Security,
    /// Status.
    Status,
    /// Belief.
    Belief,
    /// Commitment.
    Commitment,
    /// Knowledge.
    Knowledge,
    /// Commons.
    Commons,
    /// Negative exchange (coercion, embargo).
    Negative,
}

impl Medium {
    /// Name of the medium.
    pub fn name(self) -> Text {
        match self {
            Medium::Goods => t("goods", "財"),
            Medium::People => t("people", "人"),
            Medium::Security => t("security", "安全保障"),
            Medium::Status => t("status", "地位"),
            Medium::Belief => t("belief", "信仰"),
            Medium::Commitment => t("commitment", "コミットメント"),
            Medium::Knowledge => t("knowledge", "知識"),
            Medium::Commons => t("commons", "コモンズ"),
            Medium::Negative => t("negative", "否定的"),
        }
    }
}

/// Number of protocols.
pub const PROTOCOL_COUNT: usize = 28;

/// An exchange protocol: the 15 of InterRegimeExchange.md §5 and the 13 added (†) in StagesAndSystems.md §8.3.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Protocol {
    /// Gift exchange: the universal fallback.
    Gift,
    /// Silent trade and border barter.
    SilentTrade,
    /// Raid.
    Raid,
    /// Tribute and investiture.
    Tribute,
    /// Port of trade and administered trade.
    PortOfTrade,
    /// Market trade in currency.
    MarketTrade,
    /// Bilateral clearing and barter agreement.
    BilateralClearing,
    /// Multilateral clearing union.
    MultilateralClearing,
    /// Concession and joint venture.
    ConcessionJv,
    /// Special economic zone.
    SpecialEconomicZone,
    /// Unequal treaty and forced opening.
    UnequalTreaty,
    /// Smuggling.
    Smuggling,
    /// Aid and development finance.
    Aid,
    /// Interstellar delayed trade.
    InterstellarTrade,
    /// Xeno-protocol.
    XenoProtocol,
    /// Private-order network †.
    PrivateOrderNetwork,
    /// Marriage alliance, fosterage and hostage †.
    MarriageAlliance,
    /// Labor migration and remittance †.
    LaborMigration,
    /// Captive and recruit trade †.
    CaptiveTrade,
    /// Protection payment and subsidy †.
    ProtectionPayment,
    /// Military service contract †.
    MilitaryService,
    /// Pilgrimage and endowment flows †.
    PilgrimageEndowment,
    /// Sovereign lending and conditionality †.
    SovereignLending,
    /// Monetary and customs union †.
    MonetaryUnion,
    /// Licensing and expert exchange †.
    Licensing,
    /// Data and compute exchange †.
    DataCompute,
    /// Commons treaty †.
    CommonsTreaty,
    /// Sanction and export control †.
    Sanction,
}

/// Static parameters of a protocol.
#[derive(Clone, Copy, Debug)]
pub struct ProtocolSpec {
    /// Name.
    pub name: Text,
    /// Medium of exchange.
    pub medium: Medium,
    /// True for the 13 protocols added in StagesAndSystems.md §8.3.
    pub added: bool,
    /// Minimum capability band of the system(s) using it.
    pub min_band: u8,
    /// Maximum annual flow as a share of the smaller economy.
    pub volume: f64,
    /// Share lost to transaction costs.
    pub friction: f64,
    /// Technology and information leakage.
    pub leakage: f64,
    /// Contamination coefficient κ_p.
    pub kappa: f64,
    /// Quarantine intrinsic to the protocol (administered enclaves).
    pub quarantine: f64,
    /// Minimum mutual trust to open the channel.
    pub trust_min: f64,
    /// Yearly trust change the protocol itself produces.
    pub trust_drift: f64,
    /// Share of last year's trade imbalance that persists (ledger settlement remembers).
    pub balance_memory: f64,
    /// One side acting on the other suffices (raid, treaty, sanction, smuggling).
    pub unilateral: bool,
    /// Extracts from the weaker side.
    pub hostile: bool,
    /// The acting side needs a band lead over the other.
    pub needs_lead: bool,
    /// Access by valuation class (N, P, A, R, M, X).
    pub by_class: [Access; CLASS_COUNT],
}

const NV: Access = Access::Native;
const NO: Access = Access::Unavailable;
const fn gw(kind: GatewayKind) -> Access {
    Access::Gateway(kind)
}

const fn spec(
    name: Text,
    medium: Medium,
    added: bool,
    min_band: u8,
    shape: [f64; 4],
    trust: [f64; 3],
    by_class: [Access; CLASS_COUNT],
) -> ProtocolSpec {
    ProtocolSpec {
        name,
        medium,
        added,
        min_band,
        volume: shape[0],
        friction: shape[1],
        leakage: shape[2],
        kappa: shape[3],
        quarantine: 0.0,
        trust_min: trust[0],
        trust_drift: trust[1],
        balance_memory: trust[2],
        unilateral: false,
        hostile: false,
        needs_lead: false,
        by_class,
    }
}

const fn with_quarantine(mut s: ProtocolSpec, q: f64) -> ProtocolSpec {
    s.quarantine = q;
    s
}

const fn one_sided(mut s: ProtocolSpec, hostile: bool, needs_lead: bool) -> ProtocolSpec {
    s.unilateral = true;
    s.hostile = hostile;
    s.needs_lead = needs_lead;
    s
}

/// Reversion of the trade balance under price settlement.
const MEM_PRICE: f64 = 0.75;
/// Reversion of the balance under ledger, tribute or credit settlement (imbalances accumulate).
const MEM_LEDGER: f64 = 0.97;

/// Protocol table in `Protocol` declaration order (volume, friction, leakage, κ | trust min, drift, balance memory).
static PROTOCOLS: [ProtocolSpec; PROTOCOL_COUNT] = [
    spec(
        t("Gift exchange", "贈与交換"),
        Medium::Goods,
        false,
        0,
        [VOL_LOW, 0.05, 0.05, K_LOW],
        [0.10, 0.03, MEM_LEDGER],
        [NV, NV, NV, NV, NV, NV],
    ),
    spec(
        t("Silent trade / border barter", "沈黙交易・境界物々交換"),
        Medium::Goods,
        false,
        0,
        [VOL_VLOW, 0.35, 0.02, 0.0],
        [0.0, 0.005, MEM_PRICE],
        [NV, NV, NV, NV, NV, NO],
    ),
    one_sided(
        spec(
            t("Raid", "略奪"),
            Medium::Security,
            false,
            0,
            [0.06, 0.0, 0.20, K_LOW],
            [0.0, -0.08, MEM_PRICE],
            [NV, NV, NO, NV, NO, NO],
        ),
        true,
        false,
    ),
    spec(
        t("Tribute and investiture", "朝貢と冊封"),
        Medium::Status,
        false,
        2,
        [VOL_MED, 0.18, 0.08, K_LOW],
        [0.35, 0.0, MEM_LEDGER],
        [NO, NV, NV, NO, gw(GatewayKind::Embassy), NO],
    ),
    with_quarantine(
        spec(
            t("Port of trade / administered trade", "交易港・管理交易"),
            Medium::Goods,
            false,
            2,
            [VOL_MED, 0.18, 0.08, K_LOW],
            [0.30, 0.005, MEM_PRICE],
            [
                gw(GatewayKind::TradingPost),
                gw(GatewayKind::CharteredTown),
                gw(GatewayKind::PortEnclave),
                gw(GatewayKind::PortEnclave),
                NV,
                NO,
            ],
        ),
        0.50,
    ),
    spec(
        t("Market trade in currency", "通貨による市場交易"),
        Medium::Goods,
        false,
        3,
        [VOL_HIGH, 0.08, 0.40, K_HIGH],
        [0.50, 0.0, MEM_PRICE],
        [
            NO,
            gw(GatewayKind::CharteredTown),
            gw(GatewayKind::ForeignTradeMonopoly),
            NV,
            NV,
            gw(GatewayKind::XenoBureau),
        ],
    ),
    spec(
        t(
            "Bilateral clearing / barter agreement",
            "二国間清算・バーター協定",
        ),
        Medium::Goods,
        false,
        4,
        [VOL_MED, 0.18, 0.20, K_LOW],
        [0.45, 0.0, MEM_LEDGER],
        [
            NO,
            NO,
            NV,
            NO,
            gw(GatewayKind::ClearingUnion),
            gw(GatewayKind::XenoBureau),
        ],
    ),
    spec(
        t("Multilateral clearing union", "多国間清算同盟"),
        Medium::Goods,
        false,
        5,
        [0.22, 0.18, 0.20, K_MED],
        [0.60, 0.0, MEM_LEDGER],
        [NO, NO, NV, NO, gw(GatewayKind::ClearingUnion), NO],
    ),
    spec(
        t("Concession / joint venture", "利権・合弁"),
        Medium::Knowledge,
        false,
        3,
        [VOL_MED, 0.18, 0.40, K_MED],
        [0.50, 0.0, MEM_PRICE],
        [NO, NO, gw(GatewayKind::StateTradingFirm), NV, NV, NV],
    ),
    with_quarantine(
        spec(
            t("Special Economic Zone", "経済特区"),
            Medium::Knowledge,
            false,
            6,
            [VOL_HIGH, 0.08, 0.40, 0.05],
            [0.50, 0.0, MEM_PRICE],
            [
                NO,
                gw(GatewayKind::SpecialEconomicZone),
                gw(GatewayKind::SpecialEconomicZone),
                gw(GatewayKind::SpecialEconomicZone),
                NV,
                NO,
            ],
        ),
        0.35,
    ),
    one_sided(
        spec(
            t("Unequal treaty / forced opening", "不平等条約・強制開港"),
            Medium::Negative,
            false,
            5,
            [VOL_HIGH, 0.08, 0.40, 0.08],
            [0.0, -0.06, MEM_PRICE],
            [NO, NO, NO, NV, NV, NO],
        ),
        true,
        true,
    ),
    one_sided(
        spec(
            t("Smuggling (illicit market)", "密輸（非合法市場）"),
            Medium::Goods,
            false,
            2,
            [0.12, 0.35, 0.20, K_MED],
            [0.0, -0.01, MEM_PRICE],
            [NO, NV, NV, NV, NV, NO],
        ),
        false,
        false,
    ),
    spec(
        t("Aid and development finance", "援助・開発金融"),
        Medium::Commitment,
        false,
        5,
        [VOL_MED, 0.08, 0.20, K_MED],
        [0.40, 0.01, MEM_LEDGER],
        [NO, NO, NV, NV, NV, NO],
    ),
    spec(
        t("Interstellar delayed trade", "恒星間遅延交易"),
        Medium::Knowledge,
        false,
        8,
        [VOL_LOW, 0.35, 0.05, K_LOW],
        [0.40, 0.0, MEM_LEDGER],
        [NO, NO, NV, NV, NV, NO],
    ),
    spec(
        t("Xeno-protocol", "異星プロトコル"),
        Medium::Knowledge,
        false,
        8,
        [VOL_MED, 0.20, 0.20, K_MED],
        [0.15, 0.01, MEM_LEDGER],
        [
            gw(GatewayKind::XenoBureau),
            gw(GatewayKind::XenoBureau),
            gw(GatewayKind::XenoBureau),
            gw(GatewayKind::XenoBureau),
            gw(GatewayKind::XenoBureau),
            NV,
        ],
    ),
    with_quarantine(
        spec(
            t("Private-order network †", "私的秩序ネットワーク†"),
            Medium::Goods,
            true,
            2,
            [VOL_MED, 0.18, 0.40, 0.02],
            [0.40, 0.0, MEM_PRICE],
            [NV, NV, NV, NV, NV, NO],
        ),
        0.60,
    ),
    spec(
        t(
            "Marriage alliance, fosterage, hostage †",
            "婚姻同盟・里子・人質†",
        ),
        Medium::People,
        true,
        0,
        [0.03, 0.05, 0.10, 0.02],
        [0.30, 0.02, MEM_LEDGER],
        [NV, NV, NO, NV, NO, NO],
    ),
    spec(
        t("Labor migration and remittance †", "労働移民と送金†"),
        Medium::People,
        true,
        5,
        [0.08, 0.10, 0.20, 0.05],
        [0.35, 0.0, MEM_PRICE],
        [NO, NO, gw(GatewayKind::Embassy), NV, NV, NO],
    ),
    one_sided(
        spec(
            t(
                "Captive and recruit trade † (tier 3)",
                "捕虜・新兵の交易†（階層3）",
            ),
            Medium::People,
            true,
            2,
            [0.06, 0.20, 0.30, 0.04],
            [0.0, -0.05, MEM_PRICE],
            [NV, NV, NO, NV, NO, NO],
        ),
        true,
        false,
    ),
    spec(
        t("Protection payment and subsidy †", "保護の支払いと補助金†"),
        Medium::Security,
        true,
        1,
        [0.08, 0.12, 0.10, K_LOW],
        [0.25, 0.0, MEM_LEDGER],
        [NO, NV, NV, NV, NV, NO],
    ),
    spec(
        t("Military service contract †", "軍務契約†"),
        Medium::Security,
        true,
        3,
        [0.08, 0.12, 0.15, K_LOW],
        [0.35, 0.0, MEM_LEDGER],
        [NO, NV, NV, NV, NV, NO],
    ),
    spec(
        t("Pilgrimage and endowment flows †", "巡礼と寄進の流れ†"),
        Medium::Belief,
        true,
        2,
        [0.05, 0.10, 0.20, 0.04],
        [0.30, 0.0, MEM_LEDGER],
        [NV, NV, NV, NV, NV, NO],
    ),
    spec(
        t(
            "Sovereign lending and conditionality †",
            "国家向け融資と条件づけ†",
        ),
        Medium::Commitment,
        true,
        4,
        [0.15, 0.10, 0.20, 0.05],
        [0.55, 0.0, MEM_LEDGER],
        [NO, gw(GatewayKind::CharteredTown), NV, NV, NV, NO],
    ),
    spec(
        t("Monetary and customs union †", "通貨・関税同盟†"),
        Medium::Commitment,
        true,
        5,
        [VOL_HIGH, 0.05, 0.30, 0.08],
        [0.70, 0.0, MEM_PRICE],
        [NO, NO, NO, NO, NV, NO],
    ),
    spec(
        t(
            "Licensing and expert exchange †",
            "ライセンス供与と専門家の交換†",
        ),
        Medium::Knowledge,
        true,
        4,
        [0.06, 0.10, 0.60, K_MED],
        [0.45, 0.0, MEM_PRICE],
        [NO, NO, NV, NO, NV, NV],
    ),
    spec(
        t("Data and compute exchange †", "データ・計算資源の交換†"),
        Medium::Knowledge,
        true,
        7,
        [0.15, 0.05, 0.50, 0.04],
        [0.50, 0.0, MEM_PRICE],
        [NO, NO, NO, NO, NV, NV],
    ),
    spec(
        t("Commons treaty †", "コモンズ条約†"),
        Medium::Commons,
        true,
        2,
        [0.06, 0.08, 0.05, K_LOW],
        [0.55, 0.0, MEM_PRICE],
        [NV, NV, NV, NV, NV, NO],
    ),
    one_sided(
        spec(
            t("Sanction and export control †", "制裁と輸出管理†"),
            Medium::Negative,
            true,
            5,
            [0.02, 0.50, 0.10, 0.0],
            [0.0, -0.05, MEM_PRICE],
            [NO, NO, NO, NO, NV, NO],
        ),
        true,
        true,
    ),
];

impl Protocol {
    /// Every protocol in table order.
    pub const ALL: [Protocol; PROTOCOL_COUNT] = [
        Protocol::Gift,
        Protocol::SilentTrade,
        Protocol::Raid,
        Protocol::Tribute,
        Protocol::PortOfTrade,
        Protocol::MarketTrade,
        Protocol::BilateralClearing,
        Protocol::MultilateralClearing,
        Protocol::ConcessionJv,
        Protocol::SpecialEconomicZone,
        Protocol::UnequalTreaty,
        Protocol::Smuggling,
        Protocol::Aid,
        Protocol::InterstellarTrade,
        Protocol::XenoProtocol,
        Protocol::PrivateOrderNetwork,
        Protocol::MarriageAlliance,
        Protocol::LaborMigration,
        Protocol::CaptiveTrade,
        Protocol::ProtectionPayment,
        Protocol::MilitaryService,
        Protocol::PilgrimageEndowment,
        Protocol::SovereignLending,
        Protocol::MonetaryUnion,
        Protocol::Licensing,
        Protocol::DataCompute,
        Protocol::CommonsTreaty,
        Protocol::Sanction,
    ];

    /// Position in `ALL`.
    pub fn index(self) -> usize {
        self as usize
    }

    /// Parameters of this protocol.
    pub fn spec(self) -> &'static ProtocolSpec {
        &PROTOCOLS[self.index()]
    }

    /// Class-level access to the protocol (before archetype-specific overrides).
    pub fn class_access(self, class: Class) -> Access {
        self.spec().by_class[class.index()]
    }
}
