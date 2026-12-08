//! English/Japanese names for the War and Bargaining model's enums.

use histsim_core::lab::warfare::bargaining::{BargainEvent, Mechanism, ScenarioKind};
use histsim_core::lab::warfare::battle::{
    BattleEventKind, BattleScenario, Factor, Phase, Side, SupplyState, Terrain,
};
use histsim_core::lab::warfare::campaign::{CampaignEventKind, IntentKind, Reason};

use crate::i18n::Lang;

/// Name of a side.
pub fn side_name(side: Side, lang: Lang) -> &'static str {
    match side {
        Side::A => lang.pick("Blue (you)", "青軍(自軍)"),
        Side::B => lang.pick("Red", "赤軍"),
    }
}

/// Name of a terrain.
pub fn terrain_name(terrain: Terrain, lang: Lang) -> &'static str {
    match terrain {
        Terrain::Open => lang.pick("open plain", "平原"),
        Terrain::Hills => lang.pick("hills", "丘陵"),
        Terrain::River => lang.pick("river line", "河川線"),
        Terrain::Forest => lang.pick("forest", "森林"),
    }
}

/// Name of a supply state.
pub fn supply_name(state: SupplyState, lang: Lang) -> &'static str {
    match state {
        SupplyState::Fed => lang.pick("fed", "充足"),
        SupplyState::Strained => lang.pick("strained", "逼迫"),
        SupplyState::Starving => lang.pick("starving", "飢餓"),
    }
}

/// Name of a battle phase.
pub fn phase_name(phase: Phase, lang: Lang) -> &'static str {
    match phase {
        Phase::Engagement => lang.pick("engagement", "交戦"),
        Phase::Pursuit => lang.pick("PURSUIT (one side broke)", "追撃(一方が崩壊)"),
        Phase::Finished => lang.pick("finished", "終結"),
    }
}

/// Name of a cohesion-loss factor.
pub fn factor_name(factor: Factor, lang: Lang) -> &'static str {
    match factor {
        Factor::Casualties => lang.pick("own casualties", "自軍の損害"),
        Factor::Surprise => lang.pick("surprise", "奇襲"),
        Factor::Flanking => lang.pick("flank attack", "側面攻撃"),
        Factor::Fatigue => lang.pick("march fatigue", "行軍疲労"),
        Factor::Supply => lang.pick("hunger", "飢え"),
        Factor::LeaderLoss => lang.pick("commander lost", "指揮官喪失"),
        Factor::Fortification => lang.pick("attacking fortified foe", "堅陣への攻撃"),
        Factor::Outnumbered => lang.pick("outnumbered", "数的劣勢"),
    }
}

/// Name and description of a battle scenario.
pub fn scenario_name(scenario: BattleScenario, lang: Lang) -> &'static str {
    match scenario {
        BattleScenario::CohesionBeatsNumbers => lang.pick(
            "Few drilled vs many levies (surprise + flank)",
            "少数精鋭 対 多数の徴募兵(奇襲+側面)",
        ),
        BattleScenario::EvenFight => lang.pick("Even fight on open ground", "平原での互角の戦い"),
        BattleScenario::RiverLine => lang.pick(
            "Outnumbered defenders on a river line",
            "河川線に拠る劣勢の守備側",
        ),
        BattleScenario::Starved => lang.pick("Even numbers, Red is starving", "同数、赤軍は飢餓"),
        BattleScenario::LeaderFalls => lang.pick(
            "Even fight, Red commander falls at hour 3",
            "互角、3時間目に赤軍指揮官が倒れる",
        ),
    }
}

/// Localized battle event line.
pub fn battle_event(kind: BattleEventKind, lang: Lang) -> String {
    match kind {
        BattleEventKind::LeaderKilled(side) => format!(
            "{} {}",
            side_name(side, lang),
            lang.pick("commander killed", "の指揮官が戦死")
        ),
        BattleEventKind::Broke(side) => format!(
            "{} {}",
            side_name(side, lang),
            lang.pick(
                "cohesion broke: the line dissolves",
                "の凝集力が崩壊:戦列が瓦解"
            )
        ),
        BattleEventKind::Disengaged => lang
            .pick(
                "nobody broke by nightfall: both disengage",
                "日没までどちらも崩れず:双方撤収",
            )
            .to_string(),
    }
}

/// Name of an intent kind.
pub fn intent_name(kind: IntentKind, lang: Lang) -> &'static str {
    match kind {
        IntentKind::HoldRiver => lang.pick("Hold the river", "河川線を保持せよ"),
        IntentKind::AdvanceIfEnemyWeak => {
            lang.pick("Advance if enemy weak", "敵が弱ければ前進せよ")
        }
        IntentKind::WithdrawIfOutnumbered => {
            lang.pick("Withdraw if outnumbered", "劣勢なら後退せよ")
        }
        IntentKind::Advance => lang.pick("Advance on enemy depot", "敵補給所へ前進せよ"),
    }
}

/// Describes a commander's reason for the day's move.
pub fn reason_name(reason: Reason, lang: Lang) -> &'static str {
    match reason {
        Reason::NoOrder => lang.pick("no order held: waits", "命令なし:待機"),
        Reason::FollowingOrder => lang.pick("executes the order as written", "命令どおり実行"),
        Reason::HeldPosition => lang.pick("position reached: holds", "位置に到達:保持"),
        Reason::EnemyWeak => lang.pick("estimates enemy weak: advances", "敵は弱いと推定:前進"),
        Reason::EnemyStrong => lang.pick("estimates enemy strong: holds", "敵は強いと推定:保持"),
        Reason::NoContact => lang.pick("no enemy report: probes forward", "敵情報なし:探りの前進"),
        Reason::Outnumbered => lang.pick("outnumbered: falls back", "劣勢:後退"),
        Reason::SupplyFallback => lang.pick(
            "STARVING: uses initiative, falls back to depot",
            "飢餓:裁量で補給所へ後退",
        ),
        Reason::Shaken => lang.pick(
            "cohesion too low: falls back to recover",
            "凝集力が低い:回復のため後退",
        ),
        Reason::SupplyHalt => lang.pick(
            "next node is beyond supply: halts on own initiative",
            "次の地点は補給圏外:裁量で停止",
        ),
        Reason::InContact => lang.pick("in contact", "接敵中"),
    }
}

/// Localized campaign event line.
pub fn campaign_event(kind: CampaignEventKind, lang: Lang) -> String {
    match kind {
        CampaignEventKind::OrderSent(days) => format!(
            "{} {days} {}",
            lang.pick("order sent, in transit", "命令発出、伝達中"),
            lang.pick("days", "日")
        ),
        CampaignEventKind::OrderArrived(kind) => format!(
            "{}: {}",
            lang.pick("order arrives", "命令到着"),
            intent_name(kind, lang)
        ),
        CampaignEventKind::Hungry(side, state) => {
            format!("{} {}", side_name(side, lang), supply_name(state, lang))
        }
        CampaignEventKind::Contact(node) => format!(
            "{} {node}",
            lang.pick("armies meet at node", "両軍が接触:地点")
        ),
        CampaignEventKind::DepotSeized(side) => format!(
            "{} {}",
            side_name(side, lang),
            lang.pick("seizes a depot", "が補給所を占領")
        ),
        CampaignEventKind::BattleResolved(winner) => match winner {
            Some(side) => format!(
                "{} {}",
                side_name(side, lang),
                lang.pick("won the battle; the loser retreats", "が勝利、敗者は後退")
            ),
            None => lang.pick("battle without a winner", "勝敗なし").to_string(),
        },
    }
}

/// Name of a bargaining scenario.
pub fn bargain_scenario_name(kind: ScenarioKind, lang: Lang) -> &'static str {
    match kind {
        ScenarioKind::PrivateInformation => lang.pick(
            "Border tribute: both sides underrate the other",
            "国境の貢納:双方が相手を過小評価",
        ),
        ScenarioKind::RisingRival => lang.pick(
            "Rising rival: accurate beliefs, shifting power",
            "台頭する競争者:正確な認識、力の移動",
        ),
        ScenarioKind::HolyCity => lang.pick(
            "Holy city: accurate beliefs, indivisible stake",
            "聖都:正確な認識、分割不能の争点",
        ),
        ScenarioKind::ConsistentDivisible => lang.pick(
            "Control case: accurate beliefs, divisible stake",
            "対照例:正確な認識、分割可能な争点",
        ),
    }
}

/// War aims of both sides in a scenario (design §10.1, by regime).
pub fn bargain_aims(kind: ScenarioKind, lang: Lang) -> &'static str {
    match kind {
        ScenarioKind::PrivateInformation => lang.pick(
            "You (tributary empire): tribute and nominal submission. Rival (nomadic confederation): annual payments and markets.",
            "自国(朝貢帝国):貢納と名目上の服属。相手(遊牧連合):年次の支払いと市。",
        ),
        ScenarioKind::RisingRival => lang.pick(
            "You (feudal realm): inheritance claims and homage. Rival (growing city-state republic): trade routes and hegemony.",
            "自国(封建王国):相続権と臣従。相手(成長する都市共和国):交易路と覇権。",
        ),
        ScenarioKind::HolyCity => lang.pick(
            "You (feudal realm): dynastic prestige. Rival (chiefdom): prestige and control of the ritual centre.",
            "自国(封建王国):王朝の威信。相手(首長制):威信と祭祀中心の支配。",
        ),
        ScenarioKind::ConsistentDivisible => lang.pick(
            "You (liberal capitalism): market access. Rival (mercantile absolutism): bullion and trade privileges.",
            "自国(自由資本主義):市場アクセス。相手(重商主義的絶対王政):地金と交易特権。",
        ),
    }
}

/// Name of a failure mechanism.
pub fn mechanism_name(mechanism: Mechanism, lang: Lang) -> &'static str {
    match mechanism {
        Mechanism::PrivateInformation => {
            lang.pick("Private information / bluffing", "私的情報・はったり")
        }
        Mechanism::CommitmentProblem => lang.pick(
            "Commitment problem (power shift)",
            "コミットメント問題(力の移動)",
        ),
        Mechanism::Indivisibility => lang.pick("Indivisible stake", "分割不能の争点"),
    }
}

/// Localized bargaining log line.
pub fn bargain_event(event: BargainEvent, lang: Lang) -> String {
    match event {
        BargainEvent::YearPassed => lang
            .pick("a year passes; power shifts", "1年経過:力関係が変化")
            .to_string(),
        BargainEvent::WarBroke(mechanism) => format!(
            "{}: {}",
            lang.pick("WAR breaks out", "戦争勃発"),
            mechanism_name(mechanism, lang)
        ),
        BargainEvent::Mobilized => lang
            .pick(
                "you mobilize: costly, so the rival believes it",
                "動員:費用がかかるので相手は信じる",
            )
            .to_string(),
        BargainEvent::Revealed => lang
            .pick(
                "you reveal information: cheap talk, partly believed",
                "情報開示:安価な発信、一部のみ信じられる",
            )
            .to_string(),
        BargainEvent::RivalBluffed => lang
            .pick(
                "rival boasts of strength (bluff, discounted)",
                "相手が国力を誇示(はったり、割引して解釈)",
            )
            .to_string(),
        BargainEvent::Battle { player_won, gap } => format!(
            "{} {}; {} {:+.2}",
            lang.pick("battle: you", "戦闘:自国は"),
            if player_won {
                lang.pick("won", "勝利")
            } else {
                lang.pick("lost", "敗北")
            },
            lang.pick("optimism gap now", "楽観の差は現在"),
            gap
        ),
        BargainEvent::Accepted(share) => format!(
            "{} {:.0}%",
            lang.pick("SETTLED: you receive", "合意成立:自国の取り分"),
            share * 100.0
        ),
        BargainEvent::Rejected { share, by } => format!(
            "{} {:.0}% {}",
            lang.pick("offer", "提案"),
            share * 100.0,
            if by == 0 {
                lang.pick(
                    "is below what you yourself would accept",
                    "は自国の受諾下限を下回る",
                )
            } else {
                lang.pick(
                    "rejected: the rival expects more from war",
                    "は拒否:相手は戦争でより多く得られると見る",
                )
            }
        ),
        BargainEvent::RangeOpened => lang
            .pick(
                "beliefs converged: a settlement range exists again",
                "認識が収束:合意可能な範囲が再び出現",
            )
            .to_string(),
    }
}
