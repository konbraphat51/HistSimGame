//! Words for the encounter lab: availability reasons, log events and small labels in English and Japanese.

use histsim_core::lab::encounter::{
    Access, Availability, BuildError, Event, GatewayKind, LapseReason, LogEntry, Protocol,
};

use crate::i18n::Lang;

/// Label of a side: "A" or "B".
pub fn side_label(side: usize) -> &'static str {
    if side == 0 { "A" } else { "B" }
}

/// Name of a gateway institution.
pub fn gateway_name(kind: GatewayKind, lang: Lang) -> &'static str {
    kind.spec().name.get(lang == Lang::Ja)
}

/// Name of a protocol.
pub fn protocol_name(protocol: Protocol, lang: Lang) -> &'static str {
    protocol.spec().name.get(lang == Lang::Ja)
}

/// Full reason a protocol is (not) available, as a sentence fragment.
pub fn availability_reason(state: Availability, lang: Lang) -> String {
    match state {
        Availability::Open => lang.pick("open", "開設可能").to_string(),
        Availability::Makeshift => lang
            .pick(
                "makeshift: works at half volume, unquarantined, until its gateway is built",
                "間に合わせ: ゲートウェイができるまで半量・隔離なしで機能する",
            )
            .to_string(),
        Availability::NotDesigned => lang
            .pick(
                "not designed: two decoded models have no player locus",
                "設計しない: 解読すべきモデル同士にはプレイヤーの座がない",
            )
            .to_string(),
        Availability::NeedsBand { side, band } => match lang {
            Lang::En => format!(
                "needs band C{band} (side {} is the stronger)",
                side_label(side)
            ),
            Lang::Ja => format!("段階C{band}が必要（強い側は{}）", side_label(side)),
        },
        Availability::NoAccess { side } => match lang {
            Lang::En => format!("side {} cannot speak it at all", side_label(side)),
            Lang::Ja => format!("{}側はこのプロトコルを話せない", side_label(side)),
        },
        Availability::NeedsGateway { side, gateway } => match lang {
            Lang::En => format!(
                "needs gateway: {} (side {})",
                gateway_name(gateway, lang),
                side_label(side)
            ),
            Lang::Ja => format!(
                "ゲートウェイが必要: {}（{}側）",
                gateway_name(gateway, lang),
                side_label(side)
            ),
        },
        Availability::NeedsLead => lang
            .pick(
                "needs a band lead: the acting side must be stronger",
                "段階の優位が必要: 行使する側が強くなければならない",
            )
            .to_string(),
        Availability::TrustTooLow { need, have } => match lang {
            Lang::En => format!("trust too low ({have:.2} < {need:.2})"),
            Lang::Ja => format!("信頼が低すぎる（{have:.2} < {need:.2}）"),
        },
    }
}

/// Short status code for the protocol list.
pub fn availability_code(state: Availability, lang: Lang) -> String {
    match state {
        Availability::Open => lang.pick("✓ open", "✓ 可").to_string(),
        Availability::Makeshift => lang.pick("◐ makeshift", "◐ 仮設").to_string(),
        Availability::NotDesigned => lang.pick("– n/a", "– 不可").to_string(),
        Availability::NeedsBand { band, .. } => match lang {
            Lang::En => format!("needs C{band}"),
            Lang::Ja => format!("要C{band}"),
        },
        Availability::NoAccess { .. } => lang.pick("– cannot", "– 不可").to_string(),
        Availability::NeedsGateway { .. } => lang.pick("needs gateway", "要GW").to_string(),
        Availability::NeedsLead => lang.pick("needs lead", "要優位").to_string(),
        Availability::TrustTooLow { need, .. } => match lang {
            Lang::En => format!("trust {need:.2}"),
            Lang::Ja => format!("信頼{need:.2}"),
        },
    }
}

/// How a side speaks a protocol, for the parameter lines.
pub fn access_text(access: Access, lang: Lang) -> String {
    match access {
        Access::Native => lang.pick("native", "ネイティブ").to_string(),
        Access::Gateway(g) => match lang {
            Lang::En => format!("via {}", gateway_name(g, lang)),
            Lang::Ja => format!("{}経由", gateway_name(g, lang)),
        },
        Access::Unavailable => lang.pick("cannot", "不可").to_string(),
    }
}

/// Why a gateway could not be built.
pub fn build_error_text(error: BuildError, lang: Lang) -> String {
    match error {
        BuildError::NothingToBuild => lang
            .pick(
                "no gateway is missing for this protocol",
                "このプロトコルに不足するゲートウェイはない",
            )
            .to_string(),
        BuildError::Short { side, need } => match lang {
            Lang::En => format!(
                "side {} treasury is short: needs {need:.2}",
                side_label(side)
            ),
            Lang::Ja => format!("{}側の財政が不足: {need:.2}が必要", side_label(side)),
        },
    }
}

/// Describes a log entry in one sentence with its cause.
pub fn describe_event(entry: &LogEntry, lang: Lang) -> String {
    let year = entry.year;
    let body = match entry.event {
        Event::Opened {
            protocol,
            makeshift,
        } => {
            let name = protocol_name(protocol, lang);
            match (lang, makeshift) {
                (Lang::En, false) => format!("Channel opened: {name}."),
                (Lang::En, true) => {
                    format!("Channel opened: {name} (makeshift: half volume, no quarantine).")
                }
                (Lang::Ja, false) => format!("チャネル開設: {name}。"),
                (Lang::Ja, true) => format!("チャネル開設: {name}（間に合わせ: 半量・隔離なし）。"),
            }
        }
        Event::Closed { protocol } => match lang {
            Lang::En => format!("Channel closed: {}.", protocol_name(protocol, lang)),
            Lang::Ja => format!("チャネル閉鎖: {}。", protocol_name(protocol, lang)),
        },
        Event::Lapsed { protocol, reason } => {
            let name = protocol_name(protocol, lang);
            match (lang, reason) {
                (Lang::En, LapseReason::Trust) => {
                    format!("{name} lapsed: trust fell below what it needs.")
                }
                (Lang::En, LapseReason::Access) => {
                    format!("{name} lapsed: a side no longer meets its requirements.")
                }
                (Lang::Ja, LapseReason::Trust) => {
                    format!("{name}が失効: 信頼が必要水準を下回った。")
                }
                (Lang::Ja, LapseReason::Access) => {
                    format!("{name}が失効: 一方が要件を満たさなくなった。")
                }
            }
        }
        Event::GatewayBuilt { side, kind } => {
            let name = gateway_name(kind, lang);
            match (lang, side) {
                (Lang::En, Some(s)) => format!("{} built {name}.", side_label(s)),
                (Lang::En, None) => {
                    format!("Both sides built {name} (shared upgrade: more volume, quarantined).")
                }
                (Lang::Ja, Some(s)) => format!("{}側が{name}を設けた。", side_label(s)),
                (Lang::Ja, None) => {
                    format!("双方が{name}を設けた（共有の引き上げ: 量が増え、隔離される）。")
                }
            }
        }
        Event::Failure {
            name,
            hazard,
            weaker,
        } => {
            let (v, i, d, r) = (
                hazard.volume_term * 100.0,
                hazard.imbalance_term * 100.0,
                hazard.distrust_term * 100.0,
                hazard.rate * 100.0,
            );
            let name = name.get(lang == Lang::Ja);
            match lang {
                Lang::En => format!(
                    "FAILURE: {name}. Hazard {r:.1}% = volume {v:.1} + imbalance {i:.1} + distrust {d:.1}; {} bore the loss.",
                    side_label(weaker)
                ),
                Lang::Ja => format!(
                    "失敗: {name}。ハザード{r:.1}% = 量{v:.1} + 不均衡{i:.1} + 不信{d:.1}。損失は{}側。",
                    side_label(weaker)
                ),
            }
        }
        Event::Resumed { protocol } => match lang {
            Lang::En => format!(
                "{} resumes after the suspension.",
                protocol_name(protocol, lang)
            ),
            Lang::Ja => format!("停止明け、{}が再開。", protocol_name(protocol, lang)),
        },
        Event::Contaminated { side, drift } => match lang {
            Lang::En => format!(
                "{}'s allocation has drifted {:.0}% toward its partner (contamination).",
                side_label(side),
                drift * 100.0
            ),
            Lang::Ja => format!(
                "{}側の配分が相手に向かって{:.0}%動いた（浸透）。",
                side_label(side),
                drift * 100.0
            ),
        },
        Event::Dependent { side, level } => match lang {
            Lang::En => format!(
                "{} now depends on the channel ({level:.2}): leverage for the partner.",
                side_label(side)
            ),
            Lang::Ja => format!(
                "{}側がチャネルに依存（{level:.2}）。相手のてこになる。",
                side_label(side)
            ),
        },
    };
    match lang {
        Lang::En => format!("Y{year}: {body}"),
        Lang::Ja => format!("{year}年: {body}"),
    }
}
