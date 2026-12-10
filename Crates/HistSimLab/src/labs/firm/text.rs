//! English and Japanese wording of the firm lab (terms follow `Docs/Design/PlayableFirms.ja.md`).

use histsim_core::lab::firm::{
    Absence, Blocked, EndCause, Event, EventKind, Figure, Host, NotNow, Risk, Stock, Verb,
};

use crate::i18n::Lang;

/// Name of the firm role in a host.
pub fn host_name(host: Host, lang: Lang) -> &'static str {
    match host {
        Host::Liberal => lang.pick("Liberal corporation", "自由主義型の株式会社"),
        Host::Developmental => lang.pick("National champion", "ナショナル・チャンピオン"),
        Host::Planning => lang.pick("Enterprise director", "企業長"),
        Host::Tributary => lang.pick("Tax farmer / licensed monopolist", "徴税請負人・免許独占商"),
        Host::Patronal => lang.pick("Client of a patron", "パトロンの子分"),
    }
}

/// Short name of the firm role, for tables.
pub fn host_short(host: Host, lang: Lang) -> &'static str {
    match host {
        Host::Tributary => lang.pick("Tax farmer", "徴税請負人"),
        other => host_name(other, lang),
    }
}

/// Host-independent short name of a stock.
pub fn stock_short(stock: Stock, lang: Lang) -> &'static str {
    match stock {
        Stock::Control => lang.pick("Control", "支配権"),
        Stock::Attention => lang.pick("Attention", "注意"),
        Stock::Reputation => lang.pick("Reputation", "評判"),
        Stock::Liquidity => lang.pick("Liquidity", "流動性"),
        Stock::Effort => lang.pick("Effort", "努力"),
    }
}

/// Class of the host regime (StagesAndSystems §8.1).
pub fn host_class(host: Host, lang: Lang) -> &'static str {
    match host {
        Host::Liberal => lang.pick("M liberal", "M 自由主義型"),
        Host::Developmental => lang.pick("M developmental", "M 開発型"),
        Host::Planning => lang.pick("A industrial (planning)", "A 工業型(中央計画)"),
        Host::Tributary => lang.pick("A agrarian (tributary empire)", "A 農耕型(貢納帝国)"),
        Host::Patronal => lang.pick("R patronal regime", "R パトロン型体制"),
    }
}

/// The core loop and characteristic risk of the host (PlayableFirms §5).
pub fn host_loop(host: Host, lang: Lang) -> &'static str {
    match host {
        Host::Liberal => lang.pick(
            "Compete on price and capacity, finance on credit. Fear: price war, takeover, antitrust, the cycle.",
            "価格と設備で競い、信用で資金を調達する。恐れるもの: 価格戦争、買収、独占禁止、景気循環。",
        ),
        Host::Developmental => lang.pick(
            "Hit the export target to keep credit cheap. Fear: missing twice (merger), over-borrowing in a downturn.",
            "安い信用を保つため輸出目標を達成する。恐れるもの: 2年連続の未達(合併)、不況下の借りすぎ。",
        ),
        Host::Planning => lang.pick(
            "Never worry about selling; worry about inputs, the ratchet and the inspector. No bankruptcy, only dismissal.",
            "売る心配はない。投入物、ラチェット、検査官が心配。倒産はなく、あるのは解任だけ。",
        ),
        Host::Tributary => lang.pick(
            "Advance cash to the court, collect in the province, stay in favour. Fear: confiscation.",
            "宮廷に現金を前貸しし、属州で徴収し、寵を保つ。恐れるもの: 没収。",
        ),
        Host::Patronal => lang.pick(
            "Keep a protector stronger than those who want your assets. Fear: raids, the patron's fall.",
            "資産を狙う者より強い保護者を保つ。恐れるもの: 襲撃、パトロンの失脚。",
        ),
    }
}

/// The house's yardstick in the host (PlayableFirms §4 success metrics).
pub fn yardstick_name(host: Host, lang: Lang) -> &'static str {
    match host {
        Host::Liberal => lang.pick("profit, share", "利益・シェア"),
        Host::Developmental => lang.pick("export target, growth", "輸出目標・成長"),
        Host::Planning => lang.pick("plan fulfilment, tenure", "計画達成・在任"),
        Host::Tributary => lang.pick("secured wealth, favour", "確保した富・宮廷の寵"),
        Host::Patronal => lang.pick("assets retained", "保全した資産"),
    }
}

/// Name of a stock; Control is reinterpreted per host.
pub fn stock_label(host: Host, stock: Stock, lang: Lang) -> &'static str {
    match stock {
        Stock::Control => match host {
            Host::Liberal => lang.pick("Control (votes)", "支配権(議決権)"),
            Host::Developmental | Host::Planning => lang.pick("Ministry confidence", "省の信認"),
            Host::Tributary => lang.pick("Court faction", "宮廷派閥の支持"),
            Host::Patronal => lang.pick("Patron's favour", "パトロンの寵"),
        },
        Stock::Attention => lang.pick("Attention", "経営の注意"),
        Stock::Reputation => lang.pick("Reputation/credit", "評判と信用"),
        Stock::Liquidity => lang.pick("Liquidity", "流動性"),
        Stock::Effort => lang.pick("Workforce effort", "従業員の努力"),
    }
}

/// The symbol `S_x` of a stock.
pub fn stock_symbol(stock: Stock) -> &'static str {
    match stock {
        Stock::Control => "S_c",
        Stock::Attention => "S_a",
        Stock::Reputation => "S_k",
        Stock::Liquidity => "S_f",
        Stock::Effort => "S_l",
    }
}

/// Name of a verb.
pub fn verb_name(verb: Verb, lang: Lang) -> &'static str {
    match verb {
        Verb::SetPrice => lang.pick("Set price (step up)", "価格設定(1段上げ)"),
        Verb::InvestCapacity => lang.pick("Invest on credit", "借入で設備投資"),
        Verb::CutWages => lang.pick("Cut wages / lay off", "賃下げ・解雇"),
        Verb::LobbyTariff => lang.pick("Lobby for a tariff", "関税のロビー活動"),
        Verb::AcquireRival => lang.pick("Acquire the rival", "ライバルを買収"),
        Verb::AcceptTarget => lang.pick("Accept export target", "輸出目標を受諾"),
        Verb::PolicyLoan => lang.pick("Request policy loan", "政策融資を要請"),
        Verb::Diversify => lang.pick("Diversify (named sector)", "多角化(指名部門)"),
        Verb::LobbyMinistry => lang.pick("Lobby the ministry", "省に働きかける"),
        Verb::BargainPlan => lang.pick("Bargain plan down", "計画目標を値切る"),
        Verb::HoardInputs => lang.pick("Hoard inputs", "投入物を退蔵"),
        Verb::SendExpediter => lang.pick("Send expediter", "調達屋を送る"),
        Verb::StormPeriodEnd => lang.pick("Storm at period end", "期末の突貫"),
        Verb::PadReport => lang.pick("Toggle report padding", "報告の水増し切替"),
        Verb::BidTaxFarm => lang.pick("Bid for the tax farm", "徴税請負に入札"),
        Verb::SetCollectionRate => lang.pick("Set collection rate", "徴収率を設定"),
        Verb::GiftFaction => lang.pick("Gift a court faction", "宮廷派閥に贈答"),
        Verb::HideWealth => lang.pick("Hide wealth", "財産を隠す"),
        Verb::PayPatron => lang.pick("Pay your patron", "パトロンに上納"),
        Verb::SwitchPatron => lang.pick("Switch patron", "パトロンを替える"),
        Verb::PartnerInsider => lang.pick("Partner with insider", "内部者と提携"),
        Verb::MoveOffshore => lang.pick("Move assets offshore", "資産を国外へ"),
        Verb::FileLawsuit => lang.pick("Sue in court", "裁判に訴える"),
    }
}

/// One-line description of what a verb does and risks.
pub fn verb_desc(verb: Verb, lang: Lang) -> &'static str {
    match verb {
        Verb::SetPrice => lang.pick(
            "Cycles the price 90/100/110/120 %. A higher price loses buyers (elasticity 2.5).",
            "価格を90/100/110/120%で巡回。高くすると客が減る(弾力性2.5)。",
        ),
        Verb::InvestCapacity => lang.pick(
            "+25 capacity for 40 of debt. More plant per manager leaves less attention (Penrose).",
            "借入40で能力+25。管理者1人あたりの設備が増え、注意が減る(ペンローズ)。",
        ),
        Verb::CutWages => lang.pick(
            "Saves cost now; effort sinks toward what the wage justifies; below 0.3 the workers strike.",
            "今は費用が減る。努力は賃金相応へ下がり、0.3未満でストライキ。",
        ),
        Verb::LobbyTariff => lang.pick(
            "Costs cash; success rises with reputation; 20 % risk of a scandal. A tariff lifts demand 4 years.",
            "現金を使う。成功率は評判次第、不祥事の恐れ20%。関税で需要が4年上がる。",
        ),
        Verb::AcquireRival => lang.pick(
            "+40 capacity for 60 cash; share jumps; antitrust looms above 42 % share.",
            "現金60で能力+40。シェアが跳ね、42%超で独占禁止の恐れ。",
        ),
        Verb::AcceptTarget => lang.pick(
            "Meet it: cheap credit, confidence. Miss it: confidence falls; twice in a row: merged into a rival.",
            "達成すれば安い信用と信認。未達で信認が下がり、2年連続で競合に合併される。",
        ),
        Verb::PolicyLoan => lang.pick(
            "+50 cash at the ministry's rate. Needs confidence; in a downturn heavy debt may be let fail.",
            "省の金利で現金+50。信認が必要。不況下で借入が重いと見捨てられうる。",
        ),
        Verb::Diversify => lang.pick(
            "Costs 30 cash and much attention; may fail; success adds capacity and confidence.",
            "現金30と多くの注意を使う。失敗もあり、成功で能力と信認が増す。",
        ),
        Verb::LobbyMinistry => lang.pick(
            "Costs cash; may lower the export target by 8 % and raise confidence.",
            "現金を使う。輸出目標を8%下げ、信認を上げることがある。",
        ),
        Verb::BargainPlan => lang.pick(
            "Target -8 %, but it costs ministry confidence.",
            "目標を8%下げるが、省の信認を失う。",
        ),
        Verb::HoardInputs => lang.pick(
            "+12 inputs in store (15 %/yr decay); covers a late delivery.",
            "倉庫に投入物+12(年15%減)。遅配を補う。",
        ),
        Verb::SendExpediter => lang.pick(
            "+15 off-plan inputs this year; costs liquidity and reputation.",
            "今年、計画外の投入物+15。流動性と評判を使う。",
        ),
        Verb::StormPeriodEnd => lang.pick(
            "Output +12 %, defects +10 points, effort falls.",
            "産出+12%、不良+10ポイント、努力が落ちる。",
        ),
        Verb::PadReport => lang.pick(
            "Reported output +8 %. Each padded year raises inspection risk; caught means dismissal.",
            "報告産出+8%。水増し年ごとに検査リスクが増し、露見すれば解任。",
        ),
        Verb::BidTaxFarm => lang.pick(
            "Advance 60 cash to the court for a 6-year lease; rent 50 a year.",
            "宮廷に現金60を前貸しして6年の請負。地代は年50。",
        ),
        Verb::SetCollectionRate => lang.pick(
            "Cycles 15/25/35 %. A higher take lowers compliance and raises complaints.",
            "15/25/35%で巡回。多く取ると遵守が下がり、苦情が増える。",
        ),
        Verb::GiftFaction => lang.pick(
            "+0.15 court faction support; a favoured house is confiscated less often.",
            "宮廷派閥の支持+0.15。寵のある家は没収されにくい。",
        ),
        Verb::HideWealth => lang.pick(
            "Moves 30 cash out of sight (20 % lost); the house keeps it if the entity is confiscated.",
            "現金30を隠す(20%は失う)。法人が没収されても家に残る。",
        ),
        Verb::PayPatron => lang.pick(
            "+0.20 patron's favour (more protection against raids).",
            "パトロンの寵+0.20(襲撃への保護が増す)。",
        ),
        Verb::SwitchPatron => lang.pick(
            "New patron of random strength; costs reputation; favour restarts at 0.35.",
            "強さが不定の新パトロン。評判を失い、寵は0.35から。",
        ),
        Verb::PartnerInsider => lang.pick(
            "Insider takes +10 % of profit; protection rises.",
            "内部者が利益の+10%を取る。保護が増す。",
        ),
        Verb::MoveOffshore => lang.pick(
            "25 cash out of the raiders' reach (20 % lost); the house keeps it.",
            "現金25を襲撃者の手の届かぬ所へ(20%は失う)。家に残る。",
        ),
        Verb::FileLawsuit => lang.pick("Courts are not reliable here.", "ここでは裁判所は当てにならない。"),
    }
}

/// Reason a verb is not offered in a host.
pub fn absence_text(absence: Absence, lang: Lang) -> &'static str {
    match absence {
        Absence::PricesFixed => lang.pick(
            "not available: prices are set by the committee",
            "不可: 価格は委員会が決める",
        ),
        Absence::StaffingFixed => lang.pick(
            "not available: wage fund and staffing are in the plan",
            "不可: 賃金基金と人員は計画で固定",
        ),
        Absence::InvestmentAllocated => lang.pick(
            "not available: the ministry allocates investment",
            "不可: 投資は省が割り当てる",
        ),
        Absence::NoMinistry => lang.pick(
            "not available: no ministry hands out policy loans",
            "不可: 政策融資を出す省がない",
        ),
        Absence::MergersByMinistry => lang.pick(
            "not available: the ministry decides mergers",
            "不可: 合併は省が決める",
        ),
        Absence::PricesGuided => lang.pick(
            "not available: the ministry guides prices",
            "不可: 価格は省が誘導する",
        ),
        Absence::CourtPrice => lang.pick(
            "not available: the court fixes the monopoly price",
            "不可: 独占価格は宮廷が決める",
        ),
        Absence::LicensedCapacity => lang.pick(
            "not available: capacity is fixed by the licence",
            "不可: 能力は免許で固定",
        ),
        Absence::NoReliableCourts => lang.pick(
            "not available: courts are not reliable",
            "不可: 裁判所は当てにならない",
        ),
        Absence::NotInHost => lang.pick("not available in this host", "この体制では不可"),
    }
}

/// Reason a verb cannot be performed now.
pub fn blocked_text(host: Host, blocked: Blocked, lang: Lang) -> String {
    match blocked {
        Blocked::Ended => lang
            .pick("the legal entity has ended", "法人は終了した")
            .to_string(),
        Blocked::Absent(a) => absence_text(a, lang).to_string(),
        Blocked::Already => lang
            .pick("already done this year", "今年は実行済み")
            .to_string(),
        Blocked::Short(stock) => format!(
            "{} {}",
            lang.pick("short of", "不足:"),
            stock_label(host, stock, lang)
        ),
        Blocked::NotNow(n) => match n {
            NotNow::HoldsFarm => lang.pick("you already hold the farm", "すでに請負中"),
            NotNow::NoFarm => lang.pick("you hold no farm", "請負がない"),
            NotNow::RivalGone => lang.pick(
                "the rival cannot shrink further",
                "ライバルはこれ以上縮まない",
            ),
            NotNow::WageFloor => {
                lang.pick("wages cannot fall further", "賃金はこれ以上下げられない")
            }
            NotNow::InsiderCap => lang.pick(
                "the insider already has the maximum",
                "内部者の取り分が上限",
            ),
        }
        .to_string(),
    }
}

/// Name of an end cause.
pub fn cause_name(cause: EndCause, lang: Lang) -> &'static str {
    match cause {
        EndCause::Bankruptcy => lang.pick("bankruptcy", "倒産"),
        EndCause::Takeover => lang.pick("hostile takeover", "敵対的買収"),
        EndCause::Merged => lang.pick("merged into a rival", "競合に合併"),
        EndCause::Dismissed => lang.pick("director dismissed", "企業長の解任"),
        EndCause::Confiscated => lang.pick("confiscation", "没収"),
        EndCause::Raided => lang.pick("raid by rival's patron", "ライバルの襲撃"),
    }
}

/// What the house keeps in each ending (PlayableFirms §4.1).
pub fn cause_keeps(cause: EndCause, lang: Lang) -> &'static str {
    match cause {
        EndCause::Bankruptcy => lang.pick(
            "creditors take the plant; paid-out dividends stay",
            "債権者が工場を取る。支払済みの配当は残る",
        ),
        EndCause::Takeover => lang.pick(
            "30 % of the equity is paid to the house",
            "持分の30%が家に支払われる",
        ),
        EndCause::Merged => lang.pick(
            "20 % of the equity is paid to the house",
            "持分の20%が家に支払われる",
        ),
        EndCause::Dismissed => lang.pick("only the bonuses saved stay", "貯めた賞与だけが残る"),
        EndCause::Confiscated => lang.pick("only hidden wealth is safe", "隠した富だけが無事"),
        EndCause::Raided => lang.pick("only offshore assets are safe", "国外資産だけが無事"),
    }
}

/// Name of a risk.
pub fn risk_label(risk: Risk, lang: Lang) -> &'static str {
    match risk {
        Risk::PriceWar => lang.pick("price war", "価格戦争"),
        Risk::Antitrust => lang.pick("antitrust", "独占禁止"),
        Risk::Takeover => lang.pick("takeover", "買収"),
        Risk::MinistryLetsFail => lang.pick("ministry lets you fail", "省に見捨てられる"),
        Risk::Inspection => lang.pick("inspection", "検査"),
        Risk::Confiscation => lang.pick("confiscation", "没収"),
        Risk::Complaint => lang.pick("complaint", "苦情"),
        Risk::Raid => lang.pick("raid", "襲撃"),
        Risk::PatronFalls => lang.pick("patron falls", "パトロン失脚"),
        Risk::FactionFalls => lang.pick("faction falls", "派閥の失脚"),
    }
}

/// Label of a figure; a few are worded per host.
pub fn figure_label(host: Host, figure: Figure, lang: Lang) -> &'static str {
    match figure {
        Figure::DemandPct => lang.pick("Demand", "需要"),
        Figure::HarvestPct => lang.pick("Harvest", "収穫"),
        Figure::DeliveryPct => lang.pick("Inputs arrived", "投入物の到着"),
        Figure::TreasuryPct => lang.pick("Court treasury", "宮廷の国庫"),
        Figure::RivalPct => lang.pick("Rival patrons", "ライバルの力"),
        Figure::Output => lang.pick("Output", "生産量"),
        Figure::Sales => lang.pick("Sales", "売上"),
        Figure::OperatingCost => lang.pick("Operating cost", "操業費"),
        Figure::Overhead => lang.pick("Overhead", "固定費"),
        Figure::Interest => lang.pick("Interest", "利子"),
        Figure::Payout => lang.pick("Dividend", "配当"),
        Figure::Levy => match host {
            Host::Tributary => lang.pick("Rent to court", "宮廷への地代"),
            _ => lang.pick("Tribute and cut", "上納と取り分"),
        },
        Figure::FarmYield => lang.pick("Tax-farm yield", "徴税収入"),
        Figure::Profit => lang.pick("Profit", "利益"),
        Figure::SharePct => lang.pick("Market share", "市場シェア"),
        Figure::Exports => lang.pick("Exports", "輸出"),
        Figure::ExportTarget => lang.pick("Target (accepted)", "目標(受諾時)"),
        Figure::PlanTarget => lang.pick("Plan target", "計画目標"),
        Figure::NextTarget => lang.pick("Next target", "次の目標"),
        Figure::Inputs => lang.pick("Inputs used", "使用投入物"),
        Figure::Reported => lang.pick("Reported", "報告産出"),
        Figure::FulfilmentPct => lang.pick("Fulfilment", "計画達成率"),
        Figure::DefectPct => lang.pick("Defects", "不良率"),
        Figure::ProtectionPct => lang.pick("Protection", "保護"),
        Figure::Cash => lang.pick("Cash", "現金"),
        Figure::Debt => lang.pick("Debt", "負債"),
        Figure::Capacity => lang.pick("Capacity", "能力"),
        Figure::WagePct => lang.pick("Wage level", "賃金水準"),
        Figure::PricePct => lang.pick("Price", "価格"),
        Figure::TariffYears => lang.pick("Tariff years left", "関税の残年"),
        Figure::Misses => lang.pick("Missed in a row", "連続未達"),
        Figure::Hoard => lang.pick("Hoarded inputs", "退蔵投入物"),
        Figure::Padding => lang.pick("Reports padded", "報告の水増し"),
        Figure::BelowYears => lang.pick("Years below 95 %", "95%未満の年数"),
        Figure::FarmYears => lang.pick("Farm lease left", "請負の残年"),
        Figure::CollectionPct => lang.pick("Collection rate", "徴収率"),
        Figure::CompliancePct => lang.pick("Compliance", "属州の遵守"),
        Figure::PatronPct => lang.pick("Patron strength", "パトロンの力"),
        Figure::InsiderPct => lang.pick("Insider's cut", "内部者の取り分"),
        Figure::Tenure => lang.pick("Tenure (years)", "在任(年)"),
        Figure::SecuredWealth => match host {
            Host::Patronal => lang.pick("Offshore wealth", "国外資産"),
            _ => lang.pick("Hidden wealth", "隠し財産"),
        },
        Figure::FavourPct => lang.pick("Court favour", "宮廷の寵"),
        Figure::AssetsRetained => lang.pick("Assets retained", "保全資産"),
    }
}

/// Formats a figure value (percent figures get a percent sign).
pub fn figure_value(figure: Figure, value: f64, lang: Lang) -> String {
    match figure {
        Figure::DemandPct
        | Figure::HarvestPct
        | Figure::DeliveryPct
        | Figure::TreasuryPct
        | Figure::RivalPct
        | Figure::SharePct
        | Figure::FulfilmentPct
        | Figure::DefectPct
        | Figure::ProtectionPct
        | Figure::WagePct
        | Figure::PricePct
        | Figure::CollectionPct
        | Figure::CompliancePct
        | Figure::PatronPct
        | Figure::InsiderPct
        | Figure::FavourPct => format!("{value:.0}%"),
        Figure::Padding => if value > 0.5 {
            lang.pick("yes", "はい")
        } else {
            lang.pick("no", "いいえ")
        }
        .to_string(),
        _ => format!("{value:.0}"),
    }
}

/// Renders a log event as one line.
pub fn event_text(event: &Event, lang: Lang) -> String {
    let t = |en: &'static str, ja: &'static str| lang.pick(en, ja).to_string();
    match &event.kind {
        EventKind::Did(v) => format!("{} {}", lang.pick("You:", "実行:"), verb_name(*v, lang)),
        EventKind::LobbyWon => t("Lobbying worked.", "ロビー活動が実った。"),
        EventKind::LobbyLost => t("Lobbying got nowhere.", "ロビー活動は不発。"),
        EventKind::LobbyExposed => t(
            "The lobbying leaked: scandal (reputation, control down).",
            "ロビー活動が露見し不祥事に(評判と支配権が低下)。",
        ),
        EventKind::PriceWar => t(
            "A rival started a price war: share lost this year.",
            "ライバルが価格戦争を仕掛け、今年シェアを失った。",
        ),
        EventKind::Antitrust => t(
            "Antitrust broke the firm up: capacity -25 %, fine paid.",
            "独占禁止で分割: 能力-25%、罰金を支払った。",
        ),
        EventKind::Strike => t(
            "Effort too low: the workers struck (output -30 %).",
            "努力が低すぎ、ストライキ(産出-30%)。",
        ),
        EventKind::TargetMet { exports, target } => match lang {
            Lang::En => {
                format!("Export target met ({exports} of {target}): confidence up, credit cheap.")
            }
            Lang::Ja => format!("輸出目標を達成({exports}/{target}): 信認が上がり信用が安い。"),
        },
        EventKind::TargetMissed { exports, target } => match lang {
            Lang::En => format!("Export target missed ({exports} of {target}): confidence -0.25."),
            Lang::Ja => format!("輸出目標が未達({exports}/{target}): 信認-0.25。"),
        },
        EventKind::DiversifyWon => t(
            "Diversification worked: new line, ministry pleased.",
            "多角化が成功: 新ライン、省は満足。",
        ),
        EventKind::DiversifyFailed => t(
            "Diversification failed: cash lost, reputation down.",
            "多角化に失敗: 現金を失い評判が低下。",
        ),
        EventKind::PlanResult { fulfilment, target } => match lang {
            Lang::En => format!("Plan {target}: fulfilled {fulfilment} %."),
            Lang::Ja => format!("計画{target}: 達成率{fulfilment}%。"),
        },
        EventKind::Ratchet { from, to } => match lang {
            Lang::En => format!("Ratchet: next year's target {from} -> {to}."),
            Lang::Ja => format!("ラチェット: 来年の目標 {from} -> {to}。"),
        },
        EventKind::ShortDelivery { pct } => match lang {
            Lang::En => format!("Only {pct} % of the allocated inputs arrived."),
            Lang::Ja => format!("割当の投入物は{pct}%しか届かなかった。"),
        },
        EventKind::PadCaught => t(
            "The inspector found the padded report.",
            "検査官が水増し報告を見つけた。",
        ),
        EventKind::Complaint => t(
            "The province complained to the court: support down.",
            "属州が宮廷に苦情を申し立て、支持が低下。",
        ),
        EventKind::FactionFell => t(
            "Your court faction fell from power.",
            "あなたの宮廷派閥が失脚した。",
        ),
        EventKind::FarmWon => t("You hold the tax farm.", "徴税請負を得た。"),
        EventKind::FarmExpired => t("The tax-farm lease ended.", "徴税請負の期限が切れた。"),
        EventKind::Arrears => t(
            "Could not pay the rent on time: reputation and favour down.",
            "地代を払えず、評判と寵が低下。",
        ),
        EventKind::PatronFell => t(
            "Your patron fell: protection collapsed.",
            "パトロンが失脚し、保護が崩れた。",
        ),
        EventKind::PatronSwitched => t("A new patron took you on.", "新しいパトロンが引き受けた。"),
        EventKind::Ended(cause) => format!(
            "{} {} ({})",
            lang.pick("ENTITY ENDED:", "法人が終了:"),
            cause_name(*cause, lang),
            cause_keeps(*cause, lang)
        ),
        EventKind::HouseEnded => t(
            "The house has ended: no capital left.",
            "家が終わった: 資本がない。",
        ),
        EventKind::Refounded { capital } => match lang {
            Lang::En => {
                format!("The house founded a new entity with {capital} of its kept capital.")
            }
            Lang::Ja => format!("家は保全した資本{capital}で新しい法人を設立した。"),
        },
    }
}
