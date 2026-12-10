//! English and Japanese wording of the gateway lab: scenario names, vocabularies of each side and log lines.

use histsim_core::lab::gateway::{Blocker, Event, EventKind, Extra, GatewaySim, ScenarioId, Side};

use crate::i18n::Lang;

/// Title of a scenario, as shown on the tab bar.
pub fn scenario_title(id: ScenarioId, lang: Lang) -> &'static str {
    match id {
        ScenarioId::PlanMarket => lang.pick("A x M: plan and market", "A x M: 計画と市場"),
        ScenarioId::BandCompany => lang.pick("N x M: band and company", "N x M: バンドと特許会社"),
        ScenarioId::ConfederationEmpire => {
            lang.pick("P x A: steppe and empire", "P x A: 遊牧連合と帝国")
        }
    }
}

/// What the house is in this scenario.
pub fn house_role(id: ScenarioId, lang: Lang) -> &'static str {
    match id {
        ScenarioId::PlanMarket => lang.pick(
            "You hold the foreign-trade licence",
            "あなたは外国貿易の免許を持つ家",
        ),
        ScenarioId::BandCompany => {
            lang.pick("You are the company's post", "あなたは会社の交易所である家")
        }
        ScenarioId::ConfederationEmpire => lang.pick(
            "You are the border-market guild licensed by the court",
            "あなたは宮廷が認可した国境市のギルドである家",
        ),
    }
}

/// Name of a side with its valuation class.
pub fn side_name(id: ScenarioId, side: Side, lang: Lang) -> &'static str {
    match (id, side) {
        (ScenarioId::PlanMarket, Side::Left) => lang.pick("Planned economy (A)", "計画経済（A）"),
        (ScenarioId::PlanMarket, Side::Right) => lang.pick("Market economy (M)", "市場経済（M）"),
        (ScenarioId::BandCompany, Side::Left) => {
            lang.pick("Foraging band (N)", "狩猟採集バンド（N）")
        }
        (ScenarioId::BandCompany, Side::Right) => {
            lang.pick("Chartered company (M)", "特許会社（M）")
        }
        (ScenarioId::ConfederationEmpire, Side::Left) => {
            lang.pick("Nomadic confederation (P)", "遊牧連合（P）")
        }
        (ScenarioId::ConfederationEmpire, Side::Right) => {
            lang.pick("Tributary empire (A)", "貢納帝国（A）")
        }
    }
}

/// Unit in which a side measures its own gain.
pub fn side_unit(id: ScenarioId, side: Side, lang: Lang) -> &'static str {
    match (id, side) {
        (ScenarioId::PlanMarket, Side::Left) => lang.pick("plan pts", "計画点"),
        (ScenarioId::PlanMarket, Side::Right) => lang.pick("$", "ドル"),
        (ScenarioId::BandCompany, Side::Left) => lang.pick("need pts", "必要点"),
        (ScenarioId::BandCompany, Side::Right) => lang.pick("pounds", "ポンド"),
        (ScenarioId::ConfederationEmpire, Side::Left) => lang.pick("rank pts", "威信点"),
        (ScenarioId::ConfederationEmpire, Side::Right) => lang.pick("units", "勘定"),
    }
}

/// Label of a basket line.
pub fn line_label(id: ScenarioId, line: usize, lang: Lang) -> &'static str {
    match (id, line) {
        (ScenarioId::PlanMarket, 0) => lang.pick("Timber (A gives)", "木材（計画側が出す）"),
        (ScenarioId::PlanMarket, 1) => {
            lang.pick("Machine tools (M gives)", "工作機械（市場側が出す）")
        }
        (ScenarioId::PlanMarket, 2) => lang.pick("Cash paid by M", "市場側が払う外貨"),
        (ScenarioId::PlanMarket, _) => lang.pick("Cash paid by A", "計画側が払う外貨"),
        (ScenarioId::BandCompany, 0) => lang.pick("Pelts (band gives)", "毛皮（バンドが出す）"),
        (ScenarioId::BandCompany, 1) => lang.pick("Kettles (post gives)", "鉄の鍋（交易所が出す）"),
        (ScenarioId::BandCompany, 2) => lang.pick("Blankets (post gives)", "毛布（交易所が出す）"),
        (ScenarioId::BandCompany, _) => lang.pick("Kettles on credit", "掛けで渡す鍋"),
        (ScenarioId::ConfederationEmpire, 0) => {
            lang.pick("Horses (steppe gives)", "馬（連合が出す）")
        }
        (ScenarioId::ConfederationEmpire, 1) => {
            lang.pick("Silk (empire gives)", "絹（帝国が出す）")
        }
        (ScenarioId::ConfederationEmpire, _) => {
            lang.pick("Grain (empire gives)", "穀物（帝国が出す）")
        }
    }
}

/// Name of one of the three domestic actors of a side (gains capture).
pub fn actor_name(id: ScenarioId, side: Side, k: usize, lang: Lang) -> &'static str {
    let names: [(&'static str, &'static str); 3] = match (id, side) {
        (ScenarioId::PlanMarket, Side::Left) => [
            ("Plan ministry", "計画省"),
            ("Licensed trade officials", "免許を持つ貿易官僚"),
            ("Enterprise managers (black market)", "企業長（闇市場）"),
        ],
        (ScenarioId::PlanMarket, Side::Right) => [
            ("Machine makers", "工作機械メーカー"),
            ("Timber importers", "木材輸入業者"),
            ("Consumers", "消費者"),
        ],
        (ScenarioId::BandCompany, Side::Left) => [
            ("Trader-chiefs", "交易者である首長"),
            ("Hunters", "狩人"),
            ("Elders", "長老"),
        ],
        (ScenarioId::BandCompany, Side::Right) => [
            ("Shareholders", "株主"),
            ("Post factors", "交易所の代理人"),
            ("The Crown", "王室"),
        ],
        (ScenarioId::ConfederationEmpire, Side::Left) => [
            ("The khan", "ハーン"),
            ("Clan chiefs", "氏族長"),
            ("Herders", "牧民"),
        ],
        (ScenarioId::ConfederationEmpire, Side::Right) => [
            ("The court", "宮廷"),
            ("Border guild and officials", "国境ギルドと官吏"),
            ("Frontier garrison", "辺境守備隊"),
        ],
    };
    lang.pick(names[k].0, names[k].1)
}

/// Name of the policy knob and of its current level.
pub fn policy_text(sim: &GatewaySim, lang: Lang) -> String {
    let level = sim.policy();
    match sim.scenario() {
        ScenarioId::PlanMarket => format!(
            "{} {:.0}%",
            lang.pick(
                "Tools diverted to the black market:",
                "闇市場へ横流しする工作機械:"
            ),
            sim.diversion() * 100.0
        ),
        ScenarioId::BandCompany => format!(
            "{} {:.0}%",
            lang.pick("Post markup kept in kind:", "交易所が現物で取る上乗せ:"),
            sim.friction() * 100.0
        ),
        ScenarioId::ConfederationEmpire => if level == 1 {
            lang.pick(
                "Court dresses payments as gifts to a vassal: ON",
                "宮廷が支払いを「家臣への贈り物」に偽装: する",
            )
        } else {
            lang.pick(
                "Court dresses payments as gifts to a vassal: off",
                "宮廷が支払いを「家臣への贈り物」に偽装: しない",
            )
        }
        .to_string(),
    }
}

/// Why the basket cannot be traded.
pub fn blocker_text(blocker: Blocker, lang: Lang) -> String {
    match blocker {
        Blocker::LicenceSuspended => lang
            .pick(
                "Licence suspended after the inspection: no trade this season",
                "検査の後で免許が停止: 今季は交易できない",
            )
            .to_string(),
        Blocker::MarketClosed => lang
            .pick(
                "Border market closed: no trade this season",
                "国境市が閉鎖: 今季は交易できない",
            )
            .to_string(),
        Blocker::NoHardCurrency { needed, have } => format!(
            "{} {needed:.0} > {have:.0}",
            lang.pick(
                "The plan cannot pay that much hard currency:",
                "計画側はその外貨を払えない:"
            )
        ),
        Blocker::EmptyBasket => lang
            .pick(
                "Empty basket: Enter lets the season pass",
                "かごが空: Enterで季節を送る",
            )
            .to_string(),
    }
}

/// One log line with its cause.
pub fn event_text(event: &Event, sim: &GatewaySim, lang: Lang) -> String {
    let id = sim.scenario();
    let body = match &event.kind {
        EventKind::Deal { house_gain } => format!(
            "{} {house_gain:+.1}",
            lang.pick(
                "Deal done: both sides gain in their own terms. House:",
                "成立: 双方が自分の物差しで得をした。家の収支:"
            )
        ),
        EventKind::Refused {
            side,
            gain,
            strategic,
        } => format!(
            "{} {}: {gain:+.1} {} {strategic:+.1} = {:+.1}",
            side_name(id, *side, lang),
            lang.pick("refuses", "が拒否"),
            lang.pick("gain, strategic terms", "利得、戦略項"),
            gain + strategic
        ),
        EventKind::Passed => lang
            .pick(
                "A season passed with no basket.",
                "かごなしで季節が過ぎた。",
            )
            .to_string(),
        EventKind::Blocked(blocker) => blocker_text(*blocker, lang),
        EventKind::FursShort { wanted, delivered } => format!(
            "{} {wanted} -> {delivered:.1}: {}",
            lang.pick("Trapline short of pelts:", "罠場の毛皮が足りない:"),
            lang.pick(
                "fewer animals than the band thinks",
                "動物はバンドの思うより少ない"
            )
        ),
        EventKind::Caught { fine } => format!(
            "{} -{fine:.1}; {}",
            lang.pick(
                "Inspection caught the diversion: fine",
                "検査が横流しを摘発: 罰金"
            ),
            lang.pick("licence suspended next season", "来季は免許停止")
        ),
        EventKind::Clearing { imbalance } => format!(
            "{} {imbalance:+.1}: {}",
            lang.pick(
                "Clearing imbalance forced a settlement:",
                "清算の不均衡が決済を強いた:"
            ),
            lang.pick("the house loses a share of it", "家が一部を負担する")
        ),
        EventKind::Default { written_off } => format!(
            "{} -{written_off:.1}: {}",
            lang.pick("Debt written off:", "債務を償却:"),
            lang.pick("the trapline is empty", "罠場が空になった")
        ),
        EventKind::Sharing { cohesion } => format!(
            "{} {:.0}%: {}",
            lang.pick(
                "Hunters share less, cohesion",
                "狩人が分け合わなくなる。結束"
            ),
            cohesion * 100.0,
            lang.pick("private debts grow", "私的な債務が増えた")
        ),
        EventKind::Raid {
            probability,
            loyalty,
        } => format!(
            "{} p={:.0}%, {} {:.0}%",
            lang.pick("RAID on the border:", "国境への略奪:"),
            probability * 100.0,
            lang.pick("clan loyalty", "氏族の忠誠"),
            loyalty * 100.0
        ),
        EventKind::Edict => lang
            .pick(
                "Court edict closes the border market for a year.",
                "宮廷の勅令で国境市が1年閉鎖。",
            )
            .to_string(),
    };
    format!("{}{} {body}", lang.pick("Y", "年"), event.year + 1)
}

/// Trader and unit-of-account names of the band scenario, if any.
pub fn band_names(sim: &GatewaySim) -> Option<(&str, &str)> {
    match sim.extra() {
        Extra::Band(b) => Some((b.trader.as_str(), b.unit.as_str())),
        _ => None,
    }
}
