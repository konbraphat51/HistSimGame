//! Localized names, values and explanations for the colony lab's model enums, plus number formatting.

use histsim_core::lab::colony::physics::MINUTES_PER_YEAR;
use histsim_core::lab::colony::{
    AmendmentRule, Change, ChangeKind, Charter, ClauseRow, EmergencyPowers, EventKind, ExitClause,
    GovernorSelection, LegislativeAutonomy, OrderKind, OrderOutcome, Resolution, Site, Status,
    TradeProtocol,
};

use crate::i18n::Lang;

/// Localized site name.
pub fn site_name(site: &Site, lang: Lang) -> &'static str {
    match site.name {
        "Mars" => lang.pick("Mars", "火星"),
        "Alpha Centauri" => lang.pick("Alpha Centauri", "アルファ・ケンタウリ"),
        "Tau Ceti" => lang.pick("Tau Ceti", "くじら座タウ星"),
        _ => lang.pick("TRAPPIST-1", "トラピスト1"),
    }
}

/// Pads `text` to `width` terminal cells (wide characters count double); right-aligned if `right`.
pub fn pad_cells(text: &str, width: usize, right: bool) -> String {
    let used: usize = text.chars().map(|c| if c.is_ascii() { 1 } else { 2 }).sum();
    let padding = " ".repeat(width.saturating_sub(used));
    if right {
        format!("{padding}{text}")
    } else {
        format!("{text}{padding}")
    }
}

/// Formats a duration in years as minutes, days, months or years.
pub fn format_span(years: f64) -> String {
    let minutes = years * MINUTES_PER_YEAR;
    if minutes < 180.0 {
        format!("{minutes:.0} min")
    } else if years < 1.0 / 12.0 {
        format!("{:.0} d", years * 365.25)
    } else if years < 1.0 {
        format!("{:.1} mo", years * 12.0)
    } else {
        format!("{years:.1} y")
    }
}

/// Formats a value multiplier, switching to scientific notation when large.
pub fn format_multiplier(value: f64) -> String {
    if value < 1000.0 {
        format!("{value:.2}x")
    } else {
        format!("{value:.1e}x")
    }
}

/// Short label of a colony status.
pub fn status_label(status: &Status, lang: Lang) -> String {
    match status {
        Status::Unfounded => lang.pick("not founded", "未建設").to_string(),
        Status::InTransit { landfall, .. } => match lang {
            Lang::En => format!("ship under way, lands {landfall:.1}"),
            Lang::Ja => format!("航行中・着陸 {landfall:.1} 年"),
        },
        Status::Active => lang.pick("active", "稼働中").to_string(),
        Status::Independent { since, friendly } => {
            let how = if *friendly {
                lang.pick("by agreement", "合意による")
            } else {
                lang.pick("by revolt", "反乱による")
            };
            match lang {
                Lang::En => format!("INDEPENDENT since {since:.0} ({how})"),
                Lang::Ja => format!("独立 {since:.0} 年（{how}）"),
            }
        }
    }
}

/// Governance class of a link by one-way lag (SpaceAndXenology.md §6.1).
pub fn governance_class(lag_years: f64, lang: Lang) -> &'static str {
    if lag_years < 1.0 / 52.0 {
        lang.pick("L1 supervised", "L1 監督下")
    } else if lag_years < 1.0 {
        lang.pick("L3 charter only", "L3 憲章のみ")
    } else {
        lang.pick("L4 no real-time control", "L4 リアルタイム統制不能")
    }
}

/// Name of an order type.
pub fn order_name(kind: OrderKind, lang: Lang) -> &'static str {
    match kind {
        OrderKind::RaiseRemittance => lang.pick("Raise remittance +5", "上納率 +5"),
        OrderKind::LowerRemittance => lang.pick("Lower remittance -5", "上納率 -5"),
        OrderKind::GrantDevolution => lang.pick("Grant devolution", "自治権の付与"),
        OrderKind::DispatchCommissioner => lang.pick("Send commissioner", "監察官の派遣"),
    }
}

/// Name of an order outcome.
pub fn outcome_name(outcome: OrderOutcome, lang: Lang) -> &'static str {
    match outcome {
        OrderOutcome::Applied => lang.pick("applied", "実行された"),
        OrderOutcome::Defied => lang.pick("defied (obedezco pero no cumplo)", "黙殺された"),
        OrderOutcome::Refused => lang.pick("refused (colony consent needed)", "拒否された"),
        OrderOutcome::Deferred => lang.pick("deferred to review", "見直しまで保留"),
        OrderOutcome::Moot => lang.pick("moot (colony independent)", "無効（独立済み）"),
    }
}

/// Describes one difference between belief and reality.
pub fn change_text(change: &Change, lang: Lang) -> String {
    let what = match change.kind {
        ChangeKind::Unrest => lang.pick("unrest", "不満"),
        ChangeKind::Economy => lang.pick("economy", "経済"),
        ChangeKind::Remittance => lang.pick("remittance %", "上納率%"),
        ChangeKind::Independence => {
            return lang
                .pick("colony independent", "植民地は独立済み")
                .to_string();
        }
    };
    match (change.kind, lang) {
        (ChangeKind::Remittance, _) => {
            format!("{what} {:.0}->{:.0}", change.believed, change.actual)
        }
        (_, Lang::En) => format!(
            "{what} believed {:.2}, actual {:.2}",
            change.believed, change.actual
        ),
        (_, Lang::Ja) => format!("{what} 想定{:.2} 実際{:.2}", change.believed, change.actual),
    }
}

/// Name of an event kind.
pub fn event_kind_name(kind: EventKind, lang: Lang) -> &'static str {
    match kind {
        EventKind::Crisis => lang.pick("crisis", "危機"),
        EventKind::Discovery => lang.pick("discovery", "発見"),
        EventKind::SeparatistFaction => lang.pick("separatist faction", "分離派の台頭"),
        EventKind::LoyalistFaction => lang.pick("loyalist faction", "忠誠派の台頭"),
        EventKind::Secession => lang.pick("independence", "独立"),
    }
}

/// Describes how the governor resolved an event.
pub fn resolution_text(resolution: Resolution, lang: Lang) -> String {
    match resolution {
        Resolution::ActedWithinCharter => lang
            .pick("governor acted within charter", "総督が憲章の範囲で対処")
            .to_string(),
        Resolution::ActedBroadPowers => lang
            .pick(
                "governor used broad emergency powers",
                "総督が広範な非常権限で対処",
            )
            .to_string(),
        Resolution::ActedBeyondCharter { wait_years } => match lang {
            Lang::En => format!("governor acted beyond charter (home {wait_years:.1} y away)"),
            Lang::Ja => format!("総督が憲章を超えて対処（本国まで往復{wait_years:.1}年）"),
        },
        Resolution::WaitedForHome { wait_years } => match lang {
            Lang::En => format!("governor waited for home ({wait_years:.2} y)"),
            Lang::Ja => format!("総督は本国の指示を待った（{wait_years:.2}年）"),
        },
        Resolution::Shared => lang
            .pick("find shared with home", "発見を本国と共有")
            .to_string(),
        Resolution::PartlyRetained => lang
            .pick("part of the find kept locally", "発見の一部を現地に留保")
            .to_string(),
        Resolution::CoOptedIntoAssembly => lang
            .pick("faction absorbed by the assembly", "議会が派閥を取り込んだ")
            .to_string(),
        Resolution::Unchecked => lang
            .pick("no outlet: faction grows", "受け皿がなく派閥が拡大")
            .to_string(),
        Resolution::Welcomed => lang
            .pick("loyalists back home's hand", "忠誠派が本国を後押し")
            .to_string(),
        Resolution::NegotiatedIndependence => lang
            .pick(
                "exit clause used, friendly split",
                "離脱条項により円満に独立",
            )
            .to_string(),
        Resolution::RevoltIndependence => lang
            .pick("no exit clause: revolt", "離脱条項なし・反乱で独立")
            .to_string(),
    }
}

/// Row label of the charter editor.
pub fn clause_name(row: ClauseRow, lang: Lang) -> &'static str {
    match row {
        ClauseRow::Remittance => lang.pick("Remittance share", "上納率"),
        ClauseRow::Legislature => lang.pick("Local legislature", "現地立法権"),
        ClauseRow::Emergency => lang.pick("Emergency powers", "非常権限"),
        ClauseRow::Amendment => lang.pick("Amendment rule", "改正規則"),
        ClauseRow::Governor => lang.pick("Governor succession", "総督の選任"),
        ClauseRow::Exit => lang.pick("Secession clause", "離脱条項"),
        ClauseRow::Trade => lang.pick("Trade protocol", "交易プロトコル"),
    }
}

/// Current value of a clause as text.
pub fn clause_value(charter: &Charter, row: ClauseRow, lang: Lang) -> String {
    match row {
        ClauseRow::Remittance => format!("{}%", charter.remittance_percent),
        ClauseRow::Legislature => match charter.legislature {
            LegislativeAutonomy::None => lang.pick("none (home statutes)", "なし（本国法）"),
            LegislativeAutonomy::Advisory => lang.pick("advisory council", "諮問評議会"),
            LegislativeAutonomy::Assembly => lang.pick("elected assembly", "選挙議会"),
            LegislativeAutonomy::SelfGoverning => lang.pick("self-governing", "完全自治"),
        }
        .to_string(),
        ClauseRow::Emergency => match charter.emergency {
            EmergencyPowers::Narrow => lang.pick("narrow (ask home)", "狭い（本国に照会）"),
            EmergencyPowers::Standard => {
                lang.pick("standard (life support, defence)", "標準（生命維持・防衛）")
            }
            EmergencyPowers::Broad => lang.pick("broad (governor decides)", "広い（総督が判断）"),
        }
        .to_string(),
        ClauseRow::Amendment => match charter.amendment {
            AmendmentRule::HomeDecree => lang.pick("home decree", "本国の布告"),
            AmendmentRule::JointConsent => lang.pick("joint consent", "双方の同意"),
            AmendmentRule::DecadalReview => lang.pick("decadal review", "十年ごとの見直し"),
        }
        .to_string(),
        ClauseRow::Governor => match charter.governor {
            GovernorSelection::HomeAppointed => lang.pick("home appoints", "本国が任命"),
            GovernorSelection::ElectedConfirmed => {
                lang.pick("elected, home confirms", "選挙・本国が承認")
            }
            GovernorSelection::ElectedLocally => lang.pick("elected locally", "現地選挙"),
        }
        .to_string(),
        ClauseRow::Exit => match charter.exit {
            ExitClause::NoExit => lang.pick("no exit (revolt only)", "離脱不可（反乱のみ）"),
            ExitClause::NegotiatedExit => lang.pick("negotiated exit", "交渉による離脱"),
            ExitClause::FreeExit => lang.pick("free exit", "自由な離脱"),
        }
        .to_string(),
        ClauseRow::Trade => match charter.trade {
            TradeProtocol::HomeMonopoly => lang.pick("home monopoly", "本国独占"),
            TradeProtocol::Licensed => lang.pick("licensed trade", "許可制交易"),
            TradeProtocol::OpenLedger => lang.pick("open ledger", "開放的な帳簿交易"),
        }
        .to_string(),
    }
}

/// One-line explanation of what a clause does to colony behavior.
pub fn clause_help(row: ClauseRow, lang: Lang) -> &'static str {
    match row {
        ClauseRow::Remittance => lang.pick(
            "Adds resentment (burden) and lowers local output; ledger credit flows home.",
            "負担感を高め現地の産出を下げる。台帳上の貢納が本国に入る。",
        ),
        ClauseRow::Legislature => lang.pick(
            "Devolution is the safety valve: absorbs factions, lowers rigidity.",
            "権限移譲は安全弁。派閥を吸収し、硬直度を下げる。",
        ),
        ClauseRow::Emergency => lang.pick(
            "Narrow powers + long lag: the governor must break the charter or suffer delay.",
            "権限が狭く遅延が長いと、総督は憲章を破るか遅れに耐えるしかない。",
        ),
        ClauseRow::Amendment => lang.pick(
            "How orders that change the charter are treated on arrival.",
            "憲章を変える命令が到着時にどう扱われるか。",
        ),
        ClauseRow::Governor => lang.pick(
            "Appointed governors under-report unrest; elected ones defy sooner.",
            "任命総督は不満を過小報告する。選挙総督は早く命令を黙殺する。",
        ),
        ClauseRow::Exit => lang.pick(
            "Raises or lowers the bar for independence; no exit means revolt.",
            "独立の敷居を左右する。離脱不可なら反乱になる。",
        ),
        ClauseRow::Trade => lang.pick(
            "Open trade converges identities and grows output; monopoly breeds grievance.",
            "開放交易は同一性を近づけ産出を伸ばす。独占は不満を生む。",
        ),
    }
}
