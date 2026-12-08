//! Localized wording of knowledge-lab facts: names, hazard breakdowns and event-log lines (with fog applied).

use histsim_core::lab::knowledge::{
    Component, Event, EventKind, Field, HazardBreakdown, KnowledgeWorld, NODES, Resource, Style,
};

use crate::i18n::Lang;

/// Picks between two owned strings by language.
pub fn pick(lang: Lang, en: String, ja: String) -> String {
    match lang {
        Lang::En => en,
        Lang::Ja => ja,
    }
}

/// Name of a node, or `???` when the player does not know it exists.
pub fn node_name(world: &KnowledgeWorld, node: usize, lang: Lang) -> &'static str {
    if world.known_by_player(node) {
        raw_node_name(node, lang)
    } else {
        "???"
    }
}

/// Name of a node regardless of fog.
pub fn raw_node_name(node: usize, lang: Lang) -> &'static str {
    lang.pick(NODES[node].name_en, NODES[node].name_ja)
}

/// Name of a resource.
pub fn resource_name(resource: Resource, lang: Lang) -> &'static str {
    lang.pick(resource.name_en(), resource.name_ja())
}

/// Name of a field of knowledge.
pub fn field_name(field: Field, lang: Lang) -> &'static str {
    lang.pick(field.name_en(), field.name_ja())
}

/// Name of a research style.
pub fn style_name(style: Style, lang: Lang) -> &'static str {
    let profile = style.profile();
    lang.pick(profile.name_en, profile.name_ja)
}

/// Name of a component of knowledge.
pub fn component_name(component: Component, lang: Lang) -> &'static str {
    match component {
        Component::Awareness => lang.pick("awareness", "認知"),
        Component::Codified => lang.pick("codified", "成文知"),
        Component::Tacit => lang.pick("tacit", "暗黙知"),
        Component::Embodied => lang.pick("embodied", "体化知"),
    }
}

/// Label of a polity such as `B coast`; the player's polity is marked.
pub fn polity_label(world: &KnowledgeWorld, polity: usize, lang: Lang) -> String {
    let p = &world.polities[polity];
    let letter = (b'A' + polity as u8) as char;
    let terrain = lang.pick(p.terrain_en, p.terrain_ja);
    let you = if polity == world.player {
        lang.pick(" (you)", "（自国）")
    } else {
        ""
    };
    format!("{letter} {terrain}{you}")
}

/// One-line product form of the hazard factors.
pub fn hazard_formula(b: &HazardBreakdown) -> String {
    format!(
        "h={:.3} = {:.3}×ready {:.2}×expl {:.1}×conn {:.1}×inst {:.1}×aware {:.1}{} → p={:.0}%",
        b.hazard,
        b.base,
        b.readiness,
        b.explorer_factor,
        b.connectivity_factor,
        b.institutions,
        b.awareness_boost,
        if b.funding > 1.0 { "×fund 3" } else { "" },
        b.probability * 100.0
    )
}

/// Event-log line for the player, or `None` when fog hides the event.
pub fn describe_event(world: &KnowledgeWorld, event: &Event, lang: Lang) -> Option<String> {
    let year = world.year_of(event.step);
    let body = describe_kind(world, &event.kind, lang)?;
    Some(format!("[{year}] {body}"))
}

fn describe_kind(world: &KnowledgeWorld, kind: &EventKind, lang: Lang) -> Option<String> {
    let you = world.player;
    let label = |p: usize| polity_label(world, p, lang);
    let name = |n: usize| node_name(world, n, lang);
    Some(match kind {
        EventKind::Discovered {
            polity,
            node,
            independent,
            breakdown,
        } => {
            let indep_en = if *independent { " (independent)" } else { "" };
            let indep_ja = if *independent {
                "（独立発見）"
            } else {
                ""
            };
            if *polity == you {
                pick(
                    lang,
                    format!(
                        "{} discovered in {}{}: {}",
                        name(*node),
                        label(*polity),
                        indep_en,
                        hazard_formula(breakdown)
                    ),
                    format!(
                        "{}を{}で発見{}: {}",
                        name(*node),
                        label(*polity),
                        indep_ja,
                        hazard_formula(breakdown)
                    ),
                )
            } else if world.known_by_player(*node) {
                pick(
                    lang,
                    format!("{} appears in {}", name(*node), label(*polity)),
                    format!("{}で{}が出現", label(*polity), name(*node)),
                )
            } else {
                pick(
                    lang,
                    format!("Something unknown appears in {} (???)", label(*polity)),
                    format!("{}で未知の何か（???）が出現", label(*polity)),
                )
            }
        }
        EventKind::AwarenessSpread { from, to, node } if *to == you || *from == you => pick(
            lang,
            format!(
                "{} learns that {} has {} (awareness only, no know-how)",
                label(*to),
                label(*from),
                raw_node_name(*node, Lang::En)
            ),
            format!(
                "{}は{}が{}を持つと知った（認知のみ、ノウハウなし）",
                label(*to),
                label(*from),
                raw_node_name(*node, Lang::Ja)
            ),
        ),
        EventKind::Learned {
            from,
            to,
            node,
            component,
        } if *to == you || *from == you => pick(
            lang,
            format!(
                "{} acquires {} ({}) from {}",
                label(*to),
                raw_node_name(*node, Lang::En),
                component_name(*component, Lang::En),
                label(*from)
            ),
            format!(
                "{}は{}から{}（{}）を獲得",
                label(*to),
                label(*from),
                raw_node_name(*node, Lang::Ja),
                component_name(*component, Lang::Ja)
            ),
        ),
        EventKind::Shortage {
            polity,
            node,
            carriers,
            required,
        } if *polity == you => pick(
            lang,
            format!(
                "Warning: carriers of {} fall short ({:.0} < {:.0}); skill is decaying",
                name(*node),
                carriers,
                required
            ),
            format!(
                "警告: {}の担い手が不足（{:.0} < {:.0}）。技能が失われつつある",
                name(*node),
                carriers,
                required
            ),
        ),
        EventKind::Lost { polity, node } if *polity == you => pick(
            lang,
            format!("{} lost its practice of {}", label(*polity), name(*node)),
            format!("{}は{}の実践を失った", label(*polity), name(*node)),
        ),
        EventKind::Plague {
            polity,
            before,
            after,
        } => pick(
            lang,
            format!(
                "Plague in {}: population {:.0} → {:.0}",
                label(*polity),
                before,
                after
            ),
            format!(
                "{}で疫病: 人口 {:.0} → {:.0}",
                label(*polity),
                before,
                after
            ),
        ),
        EventKind::Isolated { polity } => pick(
            lang,
            format!("{} cuts all channels", label(*polity)),
            format!("{}がすべての交流路を遮断", label(*polity)),
        ),
        EventKind::Reconnected { polity } => pick(
            lang,
            format!("{} reopens its channels", label(*polity)),
            format!("{}が交流路を再開", label(*polity)),
        ),
        EventKind::StyleChanged { polity, style } => pick(
            lang,
            format!(
                "{} adopts the {} research style (institutions disrupted)",
                label(*polity),
                style_name(*style, Lang::En)
            ),
            format!(
                "{}が研究様式を{}へ変更（制度が混乱）",
                label(*polity),
                style_name(*style, Lang::Ja)
            ),
        ),
        EventKind::Funded { node, .. } => pick(
            lang,
            format!(
                "You fund the search for {} (hazard ×3 for 10 steps)",
                name(*node)
            ),
            format!(
                "{}の探究に資金を投入（10ステップ間ハザード×3）",
                name(*node)
            ),
        ),
        _ => return None,
    })
}
