//! Localized names and event-log sentences of the allocation lab.

use histsim_core::lab::allocation::{EventKind, Good, LogEvent, PriceRegime, Role, SolverKind};

use crate::i18n::Lang;

/// Name of a good.
pub fn good_name(lang: Lang, good: Good) -> &'static str {
    match good {
        Good::Grain => lang.pick("Grain", "穀物"),
        Good::Cloth => lang.pick("Cloth", "布"),
        Good::Tools => lang.pick("Tools", "道具"),
        Good::Fuel => lang.pick("Fuel/Housing", "燃料・住"),
        Good::Luxury => lang.pick("Luxury", "奢侈品"),
    }
}

/// Name of a group.
pub fn role_name(lang: Lang, role: Role) -> &'static str {
    match role {
        Role::ValleyFarmers => lang.pick("Valley farmers", "谷の農民"),
        Role::HillWeavers => lang.pick("Hill weavers", "丘の織り手"),
        Role::RiverFarmers => lang.pick("River farmers", "河畔の農民"),
        Role::TownArtisans => lang.pick("Town artisans", "町の職人"),
        Role::Woodcutters => lang.pick("Woodcutters", "木こり"),
        Role::Officials => lang.pick("Officials", "役人"),
        Role::Elite => lang.pick("Elite/merchants", "エリート・商人"),
    }
}

/// Name of an allocation mode.
pub fn solver_name(lang: Lang, kind: SolverKind) -> &'static str {
    match kind {
        SolverKind::Reciprocity => lang.pick("Reciprocity", "互酬"),
        SolverKind::Redistribution => lang.pick("Redistribution", "再分配"),
        SolverKind::Market => lang.pick("Market", "市場"),
    }
}

/// Short name of a price regime.
pub fn regime_name(lang: Lang, regime: PriceRegime) -> &'static str {
    match regime {
        PriceRegime::Unified => lang.pick("unified", "単一"),
        PriceRegime::DualTrack => lang.pick("dual", "二重"),
        PriceRegime::Controlled => lang.pick("control", "統制"),
    }
}

/// Sentence describing a logged event.
pub fn event_text(lang: Lang, event: &LogEvent, groups: &[Role]) -> String {
    let good = |g: Good| good_name(lang, g);
    match &event.kind {
        EventKind::HarvestShock => lang
            .pick(
                "Harvest failure: grain output halves (a covariate shock)",
                "不作: 穀物の生産が半減（全員に及ぶ共変ショック）",
            )
            .to_string(),
        EventKind::MixChanged(mix) => match lang {
            Lang::En => format!(
                "Allocation mix: reciprocity {:.0}% / redistribution {:.0}% / market {:.0}%",
                mix[0] * 100.0,
                mix[1] * 100.0,
                mix[2] * 100.0
            ),
            Lang::Ja => format!(
                "配分ミックス: 互酬 {:.0}% / 再分配 {:.0}% / 市場 {:.0}%",
                mix[0] * 100.0,
                mix[1] * 100.0,
                mix[2] * 100.0
            ),
        },
        EventKind::QuotaChanged(g, rate) => match lang {
            Lang::En => format!(
                "Quota of {} set to {:.0}% of estimated need",
                good(*g),
                rate * 100.0
            ),
            Lang::Ja => format!("{}の割当を推定需要の{:.0}%に設定", good(*g), rate * 100.0),
        },
        EventKind::PlanPriceChanged(g, price) => match lang {
            Lang::En => format!("Plan price of {} set to {:.2}", good(*g), price),
            Lang::Ja => format!("{}の公定価格を{:.2}に設定", good(*g), price),
        },
        EventKind::RegimeChanged(g, regime) => match lang {
            Lang::En => format!(
                "{}: price regime now {}",
                good(*g),
                regime_name(lang, *regime)
            ),
            Lang::Ja => format!("{}: 価格体制を{}に", good(*g), regime_name(lang, *regime)),
        },
        EventKind::MonitoringChanged(level) => match lang {
            Lang::En => format!(
                "Audit level {level}: less hiding and diversion, but less planner attention"
            ),
            Lang::Ja => format!("監査レベル{level}: 隠蔽・横流しは減るが計画者の注意も減る"),
        },
        EventKind::PriorityChanged(i, tier) => match lang {
            Lang::En => format!(
                "{} moved to plan tier {}",
                role_name(lang, groups[*i]),
                tier
            ),
            Lang::Ja => format!("{}を計画の優先階層{}へ", role_name(lang, groups[*i]), tier),
        },
        EventKind::ArbitrageStarted(g) => match lang {
            Lang::En => format!(
                "Connected groups resell planned {} at the higher market price (arbitrage)",
                good(*g)
            ),
            Lang::Ja => format!(
                "コネのある集団が計画配給の{}を高い市場価格で転売（裁定）",
                good(*g)
            ),
        },
        EventKind::ArbitrageEnded(g) => match lang {
            Lang::En => format!("Resale of planned {} has ended", good(*g)),
            Lang::Ja => format!("計画配給の{}の転売が止んだ", good(*g)),
        },
        EventKind::QueueFormed(g) => match lang {
            Lang::En => format!(
                "Queue forms for {}: demand exceeds what plan or market delivers",
                good(*g)
            ),
            Lang::Ja => format!("{}に行列: 需要が計画・市場の供給を上回る", good(*g)),
        },
        EventKind::QueueCleared(g) => match lang {
            Lang::En => format!("Queue for {} has dissolved", good(*g)),
            Lang::Ja => format!("{}の行列が解消", good(*g)),
        },
        EventKind::UnderreportingGrew(g) => match lang {
            Lang::En => format!(
                "Producers of {} hide capacity so the quota is not raised (ratchet)",
                good(*g)
            ),
            Lang::Ja => format!(
                "{}の生産者が割当引き上げを恐れて生産能力を隠す（ラチェット）",
                good(*g)
            ),
        },
        EventKind::ReportGap(g) => match lang {
            Lang::En => format!(
                "Reported fulfilment of {} exceeds the true one: figures are padded",
                good(*g)
            ),
            Lang::Ja => format!("{}の報告達成率が実際を上回る: 数字の水増し", good(*g)),
        },
        EventKind::FreeRidingRose(kin) => match lang {
            Lang::En => format!(
                "Kin community {} outgrew its monitoring capacity: free-riding rises",
                kin + 1
            ),
            Lang::Ja => format!("血縁共同体{}が監視容量を超過: ただ乗りが増える", kin + 1),
        },
    }
}
