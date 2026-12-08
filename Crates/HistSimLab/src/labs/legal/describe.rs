//! Turns legal-model events, causes and archetypes into English or Japanese text.

use histsim_core::lab::legal::{BargainKind, Cause, Domain, Event, LogEntry, Stock};

use crate::i18n::Lang;

fn pick(lang: Lang, en: String, ja: String) -> String {
    match lang {
        Lang::En => en,
        Lang::Ja => ja,
    }
}

/// Short text for why a stock changed.
pub fn cause_text(lang: Lang, cause: Cause) -> &'static str {
    match cause {
        Cause::Regeneration => lang.pick("regen", "回復"),
        Cause::Taxes => lang.pick("taxes", "税収"),
        Cause::Procedure => lang.pick("bill stage", "法案の手続"),
        Cause::Patronage => lang.pick("patronage", "恩恵供与"),
        Cause::Promise => lang.pick("promise", "約束"),
        Cause::PromiseDebt => lang.pick("promise debt", "約束の負債"),
        Cause::EnforcementPush => lang.pick("enforcement push", "取締り強化"),
        Cause::Tension => lang.pick("tension", "緊張"),
        Cause::UnkeptLaw => lang.pick("unkept law", "空文化した法"),
        Cause::Evasion => lang.pick("evasion", "法逃れ"),
        Cause::Revolt => lang.pick("revolt", "反乱"),
    }
}

/// Name of a ladder level.
pub fn level_name(lang: Lang, domain: Domain, level: usize) -> &'static str {
    let ladder = domain.ladder();
    ladder[level.min(ladder.len() - 1)].get(lang == Lang::Ja)
}

/// Renders one log entry as a single line.
pub fn describe(lang: Lang, entry: &LogEntry) -> String {
    let ja = lang == Lang::Ja;
    let spec = entry.archetype.spec();
    let stage_name = |s: usize| spec.stages.get(s).map_or("?", |st| st.name.get(ja));
    let player_name = |s: usize, p: usize| {
        spec.stages
            .get(s)
            .and_then(|st| st.players.get(p))
            .map_or("?", |pl| pl.name.get(ja))
    };
    let year = entry.step / 4 + 1;
    let season = entry.step % 4 + 1;
    let head = format!("Y{year}.{season} ");
    let body = match &entry.event {
        Event::Proposed { domain, target } => pick(
            lang,
            format!(
                "Bill introduced: {} to \"{}\".",
                domain.name().en,
                level_name(Lang::En, *domain, *target)
            ),
            format!(
                "法案提出: {}を「{}」へ。",
                domain.name().ja,
                level_name(Lang::Ja, *domain, *target)
            ),
        ),
        Event::Refused => pick(
            lang,
            "No writing: custom cannot be enacted, it only drifts.".into(),
            "文字がない: 慣習は制定できず、漂うだけ。".into(),
        ),
        Event::StagePassed { stage, probability } => pick(
            lang,
            format!(
                "Passed \"{}\" (p={:.0}%).",
                stage_name(*stage),
                probability * 100.0
            ),
            format!(
                "「{}」を通過（確率{:.0}%）。",
                stage_name(*stage),
                probability * 100.0
            ),
        ),
        Event::StageBlocked {
            stage,
            probability,
            blocker,
        } => {
            let who = blocker.map_or("-", |p| player_name(*stage, p));
            pick(
                lang,
                format!(
                    "Blocked at \"{}\" (p={:.0}%); least supportive: {who}.",
                    stage_name(*stage),
                    probability * 100.0
                ),
                format!(
                    "「{}」で否決（確率{:.0}%）。最も消極的: {who}。",
                    stage_name(*stage),
                    probability * 100.0
                ),
            )
        }
        Event::Stalled { stage, short } => pick(
            lang,
            format!(
                "\"{}\" stalls: {} is too low to pay.",
                stage_name(*stage),
                short.symbol()
            ),
            format!(
                "「{}」が停滞: {}が不足。",
                stage_name(*stage),
                short.symbol()
            ),
        ),
        Event::Lapsed { stage } => pick(
            lang,
            format!(
                "The bill lapses at \"{}\"; the cost is sunk.",
                stage_name(*stage)
            ),
            format!(
                "法案は「{}」で廃案。費やした資源は戻らない。",
                stage_name(*stage)
            ),
        ),
        Event::Withdrawn => pick(
            lang,
            "Bill withdrawn; spent resources are lost.".into(),
            "法案を取り下げた。費やした資源は失われる。".into(),
        ),
        Event::Bargained {
            stage,
            player,
            kind,
        } => {
            let who = player_name(*stage, *player);
            match kind {
                BargainKind::Patronage => pick(
                    lang,
                    format!("Patronage to {who} (S_f spent)."),
                    format!("{who}へ恩恵供与（S_fを消費）。"),
                ),
                BargainKind::Promise => pick(
                    lang,
                    format!("Promise to {who} (S_k spent, debt grows)."),
                    format!("{who}へ約束（S_kを消費、負債が増える）。"),
                ),
            }
        }
        Event::Enacted { domain, level } => pick(
            lang,
            format!(
                "ENACTED: {} is now \"{}\" de jure; practice will lag.",
                domain.name().en,
                level_name(Lang::En, *domain, *level)
            ),
            format!(
                "制定: {}は法上「{}」に。実態は遅れて追随する。",
                domain.name().ja,
                level_name(Lang::Ja, *domain, *level)
            ),
        ),
        Event::Exemption {
            domain,
            stage,
            player,
        } => {
            let who = player_name(*stage, *player);
            pick(
                lang,
                format!(
                    "{who} treats the {} law as optional (de facto exemption).",
                    domain.name().en
                ),
                format!(
                    "{who}は{}の新法を事実上の適用除外とみなす。",
                    domain.name().ja
                ),
            )
        }
        Event::PracticeShifted { domain, level } => pick(
            lang,
            format!(
                "Practice in {} now looks like \"{}\".",
                domain.name().en,
                level_name(Lang::En, *domain, *level)
            ),
            format!(
                "{}の実態は「{}」に近づいた。",
                domain.name().ja,
                level_name(Lang::Ja, *domain, *level)
            ),
        ),
        Event::EnforcementPush { domain } => pick(
            lang,
            format!(
                "Enforcement push in {} (S_a, S_f spent; goodwill lost).",
                domain.name().en
            ),
            format!(
                "{}で取締りを強化（S_a・S_fを消費、反感を買う）。",
                domain.name().ja
            ),
        ),
        Event::Evasion { domain } => pick(
            lang,
            format!(
                "Evasion spreads in {}: black-market dealing, tax leakage.",
                domain.name().en
            ),
            format!("{}で法逃れが広がる。闇取引と税の漏れ。", domain.name().ja),
        ),
        Event::Revolt { domain } => pick(
            lang,
            format!(
                "REVOLT over {}: support and compliance collapse, practice snaps back.",
                domain.name().en
            ),
            format!(
                "{}をめぐる反乱: 支持と遵守が崩れ、実態は慣習へ戻る。",
                domain.name().ja
            ),
        ),
        Event::CustomShifted { domain, level } => pick(
            lang,
            format!(
                "Custom drifts: {} now resembles \"{}\".",
                domain.name().en,
                level_name(Lang::En, *domain, *level)
            ),
            format!(
                "慣習が漂う: {}は「{}」に近くなった。",
                domain.name().ja,
                level_name(Lang::Ja, *domain, *level)
            ),
        ),
        Event::ArchetypeChanged => {
            let name = spec.name.get(ja);
            pick(
                lang,
                format!("Now playing: {name}."),
                format!("切り替え: {name}。"),
            )
        }
    };
    head + &body
}

/// Short symbol-plus-name label of a stock.
pub fn stock_label(lang: Lang, stock: Stock) -> String {
    format!("{} {}", stock.symbol(), stock.name().get(lang == Lang::Ja))
}
