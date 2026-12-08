//! Bilingual wording of model events and names for the culture lab.

use histsim_core::lab::culture::{Axis, CultureLab, Event, Pop};
use ratatui::style::Color;

use crate::i18n::Lang;

/// Pop name in the display language.
pub fn pop_name(pop: &Pop, lang: Lang) -> &'static str {
    lang.pick(pop.name_en, pop.name_ja)
}

/// Axis label in the display language.
pub fn axis_name(axis: Axis, lang: Lang) -> &'static str {
    lang.pick(axis.label_en(), axis.label_ja())
}

/// Short axis label for table headers.
pub fn axis_short(axis: Axis, lang: Lang) -> &'static str {
    match lang {
        Lang::En => ["Kin", "Market", "Relig.", "Hier.", "Indiv."][axis.index()],
        Lang::Ja => ["親族", "市場", "宗教", "階層", "個人"][axis.index()],
    }
}

/// Color that signals how serious an event is.
pub fn event_color(event: &Event) -> Color {
    match event {
        Event::Cascade { .. } | Event::Crisis => Color::Red,
        Event::Shock { .. } | Event::CredibilityLow { .. } | Event::Backlash { .. } => {
            Color::Yellow
        }
        Event::Protest { .. } => Color::LightRed,
        Event::Contact { .. } | Event::PrestigeShift { .. } => Color::Cyan,
        Event::SurveyTaken { .. } => Color::Green,
        _ => Color::Gray,
    }
}

/// One-line description of an event including the numbers that explain it.
pub fn describe(event: &Event, lab: &CultureLab, lang: Lang) -> String {
    let name = |pop: usize| pop_name(&lab.pops[pop], lang);
    let on_off = |on: bool| {
        lang.pick(
            if on { "ON" } else { "OFF" },
            if on { "オン" } else { "オフ" },
        )
    };
    match event {
        Event::Contact {
            pop,
            axis,
            delta,
            intensity,
            chi,
        } => match lang {
            Lang::En => format!(
                "Contact moved {} {} {:+.2} in 5y (trade {:.1} x receptiveness {:.2})",
                name(*pop),
                axis_name(*axis, lang),
                delta,
                intensity,
                chi
            ),
            Lang::Ja => format!(
                "接触により{}の{}が5年で{:+.2}（交易{:.1} x 受容性{:.2}）",
                name(*pop),
                axis_name(*axis, lang),
                delta,
                intensity,
                chi
            ),
        },
        Event::PrestigeShift { pop, axis, delta } => match lang {
            Lang::En => format!(
                "Prestige pull: {} {} {:+.2} in 5y, copying the elite",
                name(*pop),
                axis_name(*axis, lang),
                delta
            ),
            Lang::Ja => format!(
                "威信の引力：{}の{}が5年で{:+.2}（エリートを模倣）",
                name(*pop),
                axis_name(*axis, lang),
                delta
            ),
        },
        Event::Backlash { pop, load } => match lang {
            Lang::En => format!(
                "Nativist backlash: {} feel contamination ({:.3}/yr) and sharpen identity",
                name(*pop),
                load
            ),
            Lang::Ja => format!(
                "排外的反動：{}が接触の影響（年{:.3}）を感じ、帰属意識を強めた",
                name(*pop),
                load
            ),
        },
        Event::PropagandaSet(on) => format!(
            "{} {}",
            lang.pick("Propaganda campaign", "プロパガンダ運動"),
            on_off(*on)
        ),
        Event::RepressionSet(level) => {
            format!("{} {level}/5", lang.pick("Repression level", "弾圧レベル"))
        }
        Event::TradeSet(level) => {
            format!("{} {level}/10", lang.pick("Trade intensity", "交易強度"))
        }
        Event::EliteConversionSet(on) => format!(
            "{} {}",
            lang.pick("Elite conversion", "エリート転向"),
            on_off(*on)
        ),
        Event::Shock { level } => match lang {
            Lang::En => format!(
                "Economic shock (level {level:.1}); vulnerable pops lose welfare, support falls"
            ),
            Lang::Ja => {
                format!("経済ショック（水準{level:.1}）。脆弱な集団の福利が下がり支持が落ちる")
            }
        },
        Event::CredibilityLow { credibility } => match lang {
            Lang::En => format!(
                "Propaganda credibility fell to {:.0}%: claims contradict lived experience",
                credibility * 100.0
            ),
            Lang::Ja => format!(
                "宣伝の信頼性が{:.0}%に低下：主張が生活実感と食い違う",
                credibility * 100.0
            ),
        },
        Event::SurveyTaken {
            honesty,
            mean_estimate,
            mean_reported,
        } => match lang {
            Lang::En => format!(
                "Survey: estimated true support {:.0}% vs reported {:.0}% (answers {:.0}% honest under current fear)",
                mean_estimate * 100.0,
                mean_reported * 100.0,
                honesty * 100.0
            ),
            Lang::Ja => format!(
                "調査：推定の真の支持{:.0}%、報告{:.0}%（現在の恐怖下で回答の{:.0}%が正直）",
                mean_estimate * 100.0,
                mean_reported * 100.0,
                honesty * 100.0
            ),
        },
        Event::Protest { count, share } => match lang {
            Lang::En => format!(
                "Open dissent: {count} pops speak out ({:.0}% of people); little was hidden",
                share * 100.0
            ),
            Lang::Ja => format!(
                "公然の不満：{count}集団が声を上げた（人口の{:.0}%）。隠れた不満は小さかった",
                share * 100.0
            ),
        },
        Event::Cascade {
            rounds,
            share,
            reported_before,
            reported_after,
            true_mean,
            fear,
            debt,
            shock,
        } => match lang {
            Lang::En => format!(
                "CASCADE: reported support {:.0}% -> {:.0}% (true {:.0}%); {:.0}% now speak openly after {rounds} rounds. Cause: fear {:.0}% hid it, credibility debt {:.0}% and shock {:.1} lowered the cost of speaking",
                reported_before * 100.0,
                reported_after * 100.0,
                true_mean * 100.0,
                share * 100.0,
                fear * 100.0,
                debt * 100.0,
                shock
            ),
            Lang::Ja => format!(
                "雪崩：報告支持{:.0}%→{:.0}%（真の支持{:.0}%）。{rounds}段階で人口の{:.0}%が公然化。原因：恐怖{:.0}%が隠していたが、信頼性負債{:.0}%とショック{:.1}で発言の費用が下がった",
                reported_before * 100.0,
                reported_after * 100.0,
                true_mean * 100.0,
                share * 100.0,
                fear * 100.0,
                debt * 100.0,
                shock
            ),
        },
        Event::Crisis => lang
            .pick(
                "REGIME CRISIS: open opposition is now a majority",
                "体制危機：公然たる反対が多数派になった",
            )
            .to_string(),
    }
}
