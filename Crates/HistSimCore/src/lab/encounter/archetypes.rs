//! The 26 archetypes of the atlas (ArchetypeCatalog.md plus the four new ones of StagesAndSystems.md §4–6) as static data.
//!
//! Allocation mixes are illustrative positions on the reciprocity / redistribution / market simplex.

use super::protocols::{Access, GatewayKind, Protocol};
use super::text::{Class, Text, t};

/// Number of archetypes.
pub const ARCHETYPE_COUNT: usize = 26;
/// Components of the allocation simplex: reciprocity, redistribution, market.
pub const ALLOC_PARTS: usize = 3;

/// Names of the allocation components (Polanyi, 1944).
pub fn alloc_part_name(part: usize) -> Text {
    [
        t("reciprocity", "互酬"),
        t("redistribution", "再分配"),
        t("market", "市場"),
    ][part.min(ALLOC_PARTS - 1)]
}

/// A system of the atlas.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Archetype {
    /// Band egalitarianism.
    Band,
    /// Segmentary society (new).
    Segmentary,
    /// Chiefdom / big-man.
    Chiefdom,
    /// Nomadic confederation.
    Nomadic,
    /// Early / archaic state.
    EarlyState,
    /// Tributary empire.
    Tributary,
    /// City-state republic.
    CityState,
    /// Theocracy.
    Theocracy,
    /// Feudal polity.
    Feudal,
    /// Warlord domain (new).
    Warlord,
    /// Mercantile absolutism.
    Mercantile,
    /// Colonial company-state.
    CompanyState,
    /// Liberal market capitalism.
    Liberal,
    /// Coordinated market economy.
    Coordinated,
    /// Developmental state.
    Developmental,
    /// Central planning.
    CentralPlanning,
    /// Market socialism / self-management.
    MarketSocialism,
    /// Communal federation (new).
    Communal,
    /// Corporatist authoritarianism.
    Corporatist,
    /// Single-party mobilizational regime.
    SingleParty,
    /// Petro- / rentier state.
    Rentier,
    /// Patronal regime (new).
    Patronal,
    /// Cybernetic planning.
    Cybernetic,
    /// Corporate sovereignty.
    CorporateSovereignty,
    /// Algorithmic technocracy.
    Algorithmic,
    /// Post-scarcity commons.
    PostScarcity,
}

/// Static description of an archetype.
#[derive(Clone, Copy, Debug)]
pub struct ArchetypeSpec {
    /// Name.
    pub name: Text,
    /// Valuation class (StagesAndSystems.md §8.1).
    pub class: Class,
    /// Lowest capability band at which the system exists.
    pub band_min: u8,
    /// Highest capability band in which it is typically found.
    pub band_max: u8,
    /// Starting band.
    pub band_default: u8,
    /// Allocation mix: reciprocity, redistribution, market.
    pub alloc: [f64; ALLOC_PARTS],
    /// "You are / you do".
    pub role: Text,
    /// The dilemma the lens is built around.
    pub dilemma: Text,
    /// Binding stock of the dilemma.
    pub stock: &'static str,
    /// What the system can offer.
    pub offers: Text,
    /// What it lacks.
    pub wants: Text,
    /// Protocols spoken natively beyond the class default.
    pub native: &'static [Protocol],
    /// Protocols that need a specific gateway for this archetype (overrides the class default).
    pub gateways: &'static [(Protocol, GatewayKind)],
}

#[allow(clippy::too_many_arguments)]
const fn spec(
    name: Text,
    class: Class,
    bands: [u8; 3],
    alloc: [f64; ALLOC_PARTS],
    texts: [Text; 4],
    stock: &'static str,
    native: &'static [Protocol],
    gateways: &'static [(Protocol, GatewayKind)],
) -> ArchetypeSpec {
    ArchetypeSpec {
        name,
        class,
        band_min: bands[0],
        band_max: bands[1],
        band_default: bands[2],
        alloc,
        role: texts[0],
        dilemma: texts[1],
        stock,
        offers: texts[2],
        wants: texts[3],
        native,
        gateways,
    }
}

use Protocol as P;

/// Archetype table in `Archetype` declaration order (name, class, [min, max, default band], allocation, [role, dilemma, offers, wants]).
static SPECS: [ArchetypeSpec; ARCHETYPE_COUNT] = [
    spec(
        t("Band egalitarianism", "バンド平等主義"),
        Class::N,
        [0, 2, 0],
        [0.90, 0.08, 0.02],
        [
            t(
                "The camp's shared voice: propose where to move, nobody must obey",
                "野営地の共有された声。移動を提案するが誰も従う義務はない",
            ),
            t(
                "Accumulation or command invites leveling; the answer to conflict is fission",
                "蓄積や命令は平準化を招く。対立への答えは分裂",
            ),
            t(
                "furs, wild products, land knowledge, spouses",
                "毛皮、野生の産物、土地の知識、配偶者",
            ),
            t("stone, salt, later metal", "石、塩、のちには金属"),
        ],
        "S_c",
        &[],
        &[],
    ),
    spec(
        t("Segmentary society", "分節社会"),
        Class::N,
        [1, 4, 2],
        [0.80, 0.15, 0.05],
        [
            t(
                "Elders of a lineage segment: mediate feuds, call allied segments, arrange bridewealth",
                "系統の分節の長老。抗争を調停し、同盟分節を招集し、婚資を取り決める",
            ),
            t(
                "Segments unite only against an equal enemy; unity ends with the threat",
                "分節は同規模の敵に対してのみ団結し、脅威が去れば終わる",
            ),
            t("livestock, grain, fighters", "家畜、穀物、戦士"),
            t(
                "cattle, wives, iron, outside mediation",
                "牛、妻、鉄、外部者による調停",
            ),
        ],
        "S_c",
        &[],
        &[(P::Tribute, GatewayKind::Mediator)],
    ),
    spec(
        t("Chiefdom / big-man", "首長制／ビッグマン"),
        Class::P,
        [1, 3, 1],
        [0.45, 0.50, 0.05],
        [
            t(
                "The chief's household: collect, store and give away at feasts, turning gifts into followers",
                "首長の家。集め、蓄え、饗宴で与え、贈り物を従者へ変える",
            ),
            t(
                "You must out-give rivals with what one harvest allows",
                "一度の収穫で許される範囲でライバルより多く与えねばならない",
            ),
            t(
                "prestige goods, feasts, war leaders",
                "威信財、饗宴、戦争指導者",
            ),
            t(
                "exotic valuables only chiefs can get",
                "首長だけが得られる異国の財宝",
            ),
        ],
        "S_c, S_k",
        &[],
        &[],
    ),
    spec(
        t("Nomadic confederation", "遊牧連合"),
        Class::P,
        [2, 4, 2],
        [0.35, 0.40, 0.25],
        [
            t(
                "The khan's tent: hold clans together with shares of trade and plunder",
                "ハーンの天幕。交易と略奪の取り分で氏族をまとめる",
            ),
            t(
                "Lives on farmers' goods; must extract them without destroying the source",
                "農耕民の財で生きる。源を壊さずに引き出さねばならない",
            ),
            t(
                "horses, livestock, protection, transit",
                "馬、家畜、保護、通行",
            ),
            t(
                "grain, textiles, metal, luxuries",
                "穀物、織物、金属、贅沢品",
            ),
        ],
        "S_c",
        &[],
        &[(P::MarketTrade, GatewayKind::FrontierMarket)],
    ),
    spec(
        t("Early / archaic state", "初期国家・古代国家"),
        Class::A,
        [2, 3, 2],
        [0.15, 0.75, 0.10],
        [
            t(
                "The palace or temple household: count grain, ration workers, stage ritual",
                "宮殿・神殿の家。穀物を数え、労働者に配給し、儀礼を演出する",
            ),
            t(
                "Subjects can still walk away; taxing them requires making them countable",
                "臣民はなお立ち去れる。課税には彼らを数えられる存在にせねばならない",
            ),
            t(
                "grain surplus, crafted goods, writing",
                "穀物の余剰、工芸品、文字",
            ),
            t("timber, metal, stone from afar", "遠方の木材、金属、石"),
        ],
        "S_a, S_l",
        &[],
        &[],
    ),
    spec(
        t("Tributary empire", "貢納帝国"),
        Class::A,
        [3, 5, 3],
        [0.10, 0.75, 0.15],
        [
            t(
                "The court: set quotas, rotate officials, read reports that flatter you",
                "宮廷。ノルマを定め、官吏を交代させ、阿る報告を読む",
            ),
            t(
                "Wider than your attention: delegate and lose control, or centralize and lose reach",
                "帝国は注意より広い。委任すれば統制を、集権すれば到達力を失う",
            ),
            t(
                "order, status, manufactured luxuries, coin",
                "秩序、地位、製造された贅沢品、貨幣",
            ),
            t("horses, exotica, loyal frontiers", "馬、珍品、忠実な辺境"),
        ],
        "S_a",
        &[P::Raid, P::MarketTrade],
        &[],
    ),
    spec(
        t("City-state republic", "都市国家共和国"),
        Class::M,
        [2, 4, 3],
        [0.15, 0.20, 0.65],
        [
            t(
                "The council: win votes, fund fleets, balance trade routes and factions",
                "評議会。票を得て、艦隊に資金を出し、交易路と党派の均衡を保つ",
            ),
            t(
                "Wealth comes from openness; openness imports faction and grain dependence",
                "富は開放性から生じる。開放性は党派と穀物への依存を輸入する",
            ),
            t(
                "shipping, credit, crafts, a neutral marketplace",
                "海運、信用、工芸、中立の市場",
            ),
            t("grain, timber, security", "穀物、木材、安全"),
        ],
        "S_c",
        &[],
        &[],
    ),
    spec(
        t("Theocracy", "神権政治"),
        Class::A,
        [3, 5, 3],
        [0.30, 0.60, 0.10],
        [
            t(
                "Keepers of doctrine: rule on orthodoxy, license learning, collect religious dues",
                "教義の守り手。正統性を裁定し、学問を認可し、宗教上の納付を集める",
            ),
            t(
                "Doctrine gives obedience and forbids adaptation; reinterpretation risks schism",
                "教義は服従を与え適応を禁じる。再解釈は分裂の危険を伴う",
            ),
            t(
                "legitimacy for rulers, literacy, arbitration",
                "他の統治者への正統性、識字、仲裁",
            ),
            t("protection, endowments", "保護、寄進"),
        ],
        "S_l",
        &[],
        &[],
    ),
    spec(
        t("Feudal polity", "封建政体"),
        Class::P,
        [3, 4, 3],
        [0.35, 0.50, 0.15],
        [
            t(
                "The lord among lords: grant fiefs, arrange marriages, summon vassals who may refuse",
                "諸侯の中の一領主。封を与え、婚姻を取り決め、拒みうる家臣を召集する",
            ),
            t(
                "Every grant buys service now and creates a rival later",
                "あらゆる授封は今の奉仕を買い、のちのライバルを生む",
            ),
            t(
                "land, titles, armed service, justice",
                "土地、称号、武装した奉仕、裁判",
            ),
            t("cash, luxuries, heirs", "現金、贅沢品、跡継ぎ"),
        ],
        "S_c, S_k",
        &[],
        &[],
    ),
    spec(
        t("Warlord domain", "軍閥領"),
        Class::R,
        [2, 6, 4],
        [0.10, 0.55, 0.35],
        [
            t(
                "An armed band's leader: each season plunder a district or protect and tax it",
                "武装集団の長。毎季、地区を略奪するか保護して課税するかを決める",
            ),
            t(
                "Plunder pays today; protection pays only if you will still be here tomorrow",
                "略奪は今日報われ、保護は明日もここにいる場合にのみ報われる",
            ),
            t(
                "protection, access to a resource you hold",
                "保護、保有する資源へのアクセス",
            ),
            t(
                "weapons, pay for soldiers, recognition",
                "武器、兵士への給与、承認",
            ),
        ],
        "S_f",
        &[],
        &[(P::MarketTrade, GatewayKind::OffshoreIntermediary)],
    ),
    spec(
        t("Mercantile absolutism", "重商主義的絶対王政"),
        Class::M,
        [4, 4, 4],
        [0.05, 0.45, 0.50],
        [
            t(
                "The crown's council: charter monopolies, borrow, build fleets, fight for bullion",
                "王室の評議会。独占を特許し、借り入れ、艦隊を造り、地金を求めて戦う",
            ),
            t(
                "War needs credit; credit needs a ruler who can be refused",
                "戦争には信用が要り、信用には拒まれ得る統治者が要る",
            ),
            t(
                "charters, protected markets, naval power",
                "特許、保護された市場、海軍力",
            ),
            t(
                "bullion, colonial staples, loans",
                "地金、植民地の主要産品、融資",
            ),
        ],
        "S_f, S_k",
        &[],
        &[],
    ),
    spec(
        t("Colonial company-state", "植民地会社国家"),
        Class::R,
        [4, 5, 4],
        [0.05, 0.30, 0.65],
        [
            t(
                "The board, months from its agents: write instructions that arrive stale",
                "代理人から数か月離れた取締役会。届く頃には古びた指示を書く",
            ),
            t(
                "Agents trade for themselves; the charter can be revoked at home",
                "代理人は私的に交易する。特許は本国で取り消され得る",
            ),
            t(
                "long-distance arbitrage, armed shipping",
                "長距離の裁定取引、武装した海運",
            ),
            t("charter renewal, local allies", "特許の更新、現地の同盟者"),
        ],
        "S_k, S_a",
        &[],
        &[],
    ),
    spec(
        t("Liberal market capitalism", "自由市場資本主義"),
        Class::M,
        [5, 7, 5],
        [0.05, 0.15, 0.80],
        [
            t(
                "The cabinet: legislate, tax, regulate; you do not own production",
                "内閣。立法し、課税し、規制する。生産は所有しない",
            ),
            t(
                "You steer only by rules and budgets, on an electoral clock",
                "操縦できるのは規則と予算だけで、選挙の時計に縛られる",
            ),
            t(
                "capital, technology, a reserve currency, open markets",
                "資本、技術、準備通貨、開かれた市場",
            ),
            t("resources, labor, markets", "資源、労働、市場"),
        ],
        "S_c",
        &[],
        &[],
    ),
    spec(
        t("Coordinated market economy", "調整型市場経済"),
        Class::M,
        [6, 7, 6],
        [0.15, 0.35, 0.50],
        [
            t(
                "Chair of a three-sided table: state, unions, employers",
                "三者の卓の議長。国家、労組、使用者",
            ),
            t(
                "Nothing moves without agreement; agreement is slow and excludes outsiders",
                "合意なしには何も動かない。合意は遅く部外者を排除する",
            ),
            t(
                "high-quality manufactures, stability",
                "高品質の製造品、安定",
            ),
            t("energy, export markets", "エネルギー、輸出市場"),
        ],
        "S_k",
        &[],
        &[],
    ),
    spec(
        t("Developmental state", "開発国家"),
        Class::M,
        [5, 6, 6],
        [0.05, 0.45, 0.50],
        [
            t(
                "The pilot ministry: ration credit and foreign exchange to firms that hit export targets",
                "水先案内の省庁。輸出目標を達成した企業に信用と外貨を配給する",
            ),
            t(
                "Discipline the firms you created before they capture you",
                "自らが作った企業に捕らえられる前に規律づけねばならない",
            ),
            t(
                "cheap manufactures, a disciplined workforce",
                "安価な製造品、規律ある労働力",
            ),
            t(
                "technology, raw materials, market access",
                "技術、原料、市場アクセス",
            ),
        ],
        "S_a",
        &[],
        &[],
    ),
    spec(
        t("Central planning", "中央計画"),
        Class::A,
        [5, 6, 5],
        [0.05, 0.90, 0.05],
        [
            t(
                "The planning commission: issue targets and balances, read reports you know are padded",
                "計画委員会。目標と物資バランスを発し、水増しと知る報告を読む",
            ),
            t(
                "You command everything and know little of it",
                "すべてを指令しながら、そのほとんどを知らない",
            ),
            t("raw materials, heavy industry, arms", "原料、重工業、武器"),
            t(
                "grain, machine tools, hard currency",
                "穀物、工作機械、外貨",
            ),
        ],
        "S_a",
        &[P::PortOfTrade, P::BilateralClearing],
        &[],
    ),
    spec(
        t(
            "Market socialism / self-management",
            "市場社会主義／自主管理",
        ),
        Class::M,
        [5, 6, 5],
        [0.15, 0.30, 0.55],
        [
            t(
                "A federation of worker-run firms and republics: arbitrate between councils",
                "労働者運営の企業と共和国の連邦。評議会間を調停する",
            ),
            t(
                "Workers vote themselves income, not investment",
                "労働者は投資ではなく自分の所得に票を投じる",
            ),
            t(
                "mid-tech goods, a non-aligned broker role",
                "中位技術の財、非同盟の仲介者という役割",
            ),
            t("credit, energy", "信用、エネルギー"),
        ],
        "S_c",
        &[P::BilateralClearing],
        &[],
    ),
    spec(
        t("Communal federation", "コミューン連邦"),
        Class::N,
        [5, 8, 5],
        [0.70, 0.20, 0.10],
        [
            t(
                "A congress of recallable delegates: carry mandates up and proposals down",
                "リコール可能な代議員の会議。委任を上へ、提案を下へ運ぶ",
            ),
            t(
                "Equality holds while exit is costly and members alike; talent leaves first",
                "平等は離脱にコストがかかり成員が似通う間は保たれる。才能ある者が最初に去る",
            ),
            t("solidarity, volunteers, farm goods", "連帯、志願者、農産物"),
            t("arms, machinery, recognition", "武器、機械、承認"),
        ],
        "S_c, S_l",
        &[],
        &[(P::MarketTrade, GatewayKind::TradeOffice)],
    ),
    spec(
        t("Corporatist authoritarianism", "コーポラティズム的権威主義"),
        Class::R,
        [5, 6, 5],
        [0.10, 0.60, 0.30],
        [
            t(
                "The arbiter above licensed interest groups",
                "認可された利益集団の上に立つ調停者",
            ),
            t(
                "Order without mobilization leaves you with no one's enthusiasm",
                "動員なき秩序では誰の熱意も得られない",
            ),
            t("stability, cheap labor", "安定、安価な労働"),
            t("capital, tourism, recognition", "資本、観光、承認"),
        ],
        "S_c",
        &[P::BilateralClearing],
        &[],
    ),
    spec(
        t("Single-party mobilizational", "一党動員体制"),
        Class::A,
        [5, 6, 5],
        [0.05, 0.85, 0.10],
        [
            t(
                "The party center: run campaigns that move people faster than any budget",
                "党の中枢。どんな予算よりも速く人を動かすキャンペーンを行う",
            ),
            t(
                "Campaigns produce the reports you asked for, not the results",
                "キャンペーンは求めた報告を生むが、成果は生まない",
            ),
            t(
                "mobilized labor, ideology, patronage of movements abroad",
                "動員された労働、イデオロギー、海外の運動への庇護",
            ),
            t("technology, grain", "技術、穀物"),
        ],
        "S_l, S_a",
        &[],
        &[],
    ),
    spec(
        t("Petro- / rentier state", "石油・レンティア国家"),
        Class::R,
        [5, 7, 6],
        [0.05, 0.65, 0.30],
        [
            t(
                "The distributor of a rent you did not have to tax",
                "課税せずに手に入れた地代の分配者",
            ),
            t(
                "You owe citizens nothing and they owe you nothing, until the price falls",
                "市民に何も負わず、市民も負わない。価格が下がるまでは",
            ),
            t("one commodity, capital surpluses", "一つの商品、資本の余剰"),
            t(
                "everything else, labor, security",
                "それ以外のすべて、労働、安全",
            ),
        ],
        "S_f",
        &[],
        &[],
    ),
    spec(
        t("Patronal regime", "パトロン型体制"),
        Class::R,
        [6, 7, 6],
        [0.10, 0.45, 0.45],
        [
            t(
                "The patron atop a pyramid of clients: hand out and withdraw access to courts, licenses, contracts",
                "顧客ピラミッドの頂点のパトロン。裁判所、免許、契約へのアクセスを与え、取り上げる",
            ),
            t(
                "Every asset is held by someone loyal, not able; succession has no rule",
                "あらゆる資産は有能でなく忠実な者が握る。継承には規則がない",
            ),
            t(
                "resources, market access for the connected",
                "資源、縁故者への市場アクセス",
            ),
            t(
                "havens for capital flight, legitimacy abroad",
                "資本の逃避先、国外での正統性",
            ),
        ],
        "S_c",
        &[],
        &[],
    ),
    spec(
        t("Cybernetic planning", "サイバネティック計画"),
        Class::A,
        [7, 8, 7],
        [0.05, 0.85, 0.10],
        [
            t(
                "The operations room: tune a live model of the economy, decide what stays outside the sensors",
                "作戦室。経済の稼働中のモデルを調整し、センサーの外に置くものを決める",
            ),
            t(
                "What is not measured is not planned; what is measured gets gamed",
                "測られないものは計画されず、測られるものは操作される",
            ),
            t("coordination, forecasts", "調整、予測"),
            t(
                "rare inputs, trustworthy data",
                "希少な投入物、信頼できるデータ",
            ),
        ],
        "S_a",
        &[P::DataCompute, P::BilateralClearing],
        &[],
    ),
    spec(
        t("Corporate sovereignty", "企業主権"),
        Class::M,
        [7, 8, 7],
        [0.05, 0.20, 0.75],
        [
            t(
                "The board of a firm that is also the government",
                "政府でもある企業の取締役会",
            ),
            t(
                "Residents are customers who can leave, or employees who cannot",
                "住民は去れる顧客か、去れない従業員である",
            ),
            t(
                "jurisdiction as a service, capital",
                "サービスとしての管轄権、資本",
            ),
            t("residents, host recognition", "住民、受け入れ側の承認"),
        ],
        "S_c",
        &[],
        &[],
    ),
    spec(
        t("Algorithmic technocracy", "アルゴリズム的テクノクラシー"),
        Class::X,
        [7, 8, 7],
        [0.05, 0.40, 0.55],
        [
            t(
                "The human council that ratifies machine-drafted policy",
                "機械が起草した政策を承認する人間の評議会",
            ),
            t(
                "The drafts are better than yours and you cannot say why",
                "草案はあなたのものより優れているが、なぜかを説明できない",
            ),
            t("policy models, optimization", "政策モデル、最適化"),
            t("legitimacy", "正統性"),
        ],
        "S_l",
        &[P::MarketTrade, P::DataCompute],
        &[],
    ),
    spec(
        t("Post-scarcity commons", "ポスト欠乏コモンズ"),
        Class::N,
        [7, 8, 8],
        [0.85, 0.10, 0.05],
        [
            t(
                "A constitutional convention that never ends: design rules for attention, status, irreversible choices",
                "終わらない憲法制定会議。注意、地位、不可逆な選択の規則を設計する",
            ),
            t(
                "With goods free, what stays scarce is trust and meaning",
                "財が無料になると、希少なまま残るのは信頼と意味",
            ),
            t("designs, culture, hospitality", "設計、文化、もてなし"),
            t("novelty, unique places", "目新しさ、唯一無二の場所"),
        ],
        "S_l",
        &[P::Licensing],
        &[],
    ),
];

impl Archetype {
    /// Every archetype in atlas order.
    pub const ALL: [Archetype; ARCHETYPE_COUNT] = [
        Archetype::Band,
        Archetype::Segmentary,
        Archetype::Chiefdom,
        Archetype::Nomadic,
        Archetype::EarlyState,
        Archetype::Tributary,
        Archetype::CityState,
        Archetype::Theocracy,
        Archetype::Feudal,
        Archetype::Warlord,
        Archetype::Mercantile,
        Archetype::CompanyState,
        Archetype::Liberal,
        Archetype::Coordinated,
        Archetype::Developmental,
        Archetype::CentralPlanning,
        Archetype::MarketSocialism,
        Archetype::Communal,
        Archetype::Corporatist,
        Archetype::SingleParty,
        Archetype::Rentier,
        Archetype::Patronal,
        Archetype::Cybernetic,
        Archetype::CorporateSovereignty,
        Archetype::Algorithmic,
        Archetype::PostScarcity,
    ];

    /// Position in `ALL`.
    pub fn index(self) -> usize {
        self as usize
    }

    /// Static description.
    pub fn spec(self) -> &'static ArchetypeSpec {
        &SPECS[self.index()]
    }

    /// How this archetype can speak `protocol`: archetype overrides first, then the class default.
    pub fn access(self, protocol: Protocol) -> Access {
        let spec = self.spec();
        if let Some((_, gateway)) = spec.gateways.iter().find(|(p, _)| *p == protocol) {
            return Access::Gateway(*gateway);
        }
        if spec.native.contains(&protocol) {
            return Access::Native;
        }
        protocol.class_access(spec.class)
    }
}
