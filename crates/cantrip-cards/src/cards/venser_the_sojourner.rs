use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, lasting_rules, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// −8's emblem (CR 114.1). An emblem has no color (CR 114.3), so its ability can target a permanent with protection from colors.
pub static EMBLEM: CardDef = CardDef {
    name: "Venser, the Sojourner emblem",
    has_cost: false,
    abilities: &[triggered(triggers::YOU_CAST_A_SPELL, effects::exile_first_target, "Whenever you cast a spell, exile target permanent.")
        .targets(&[targets::PERMANENT])],
    text: "Whenever you cast a spell, exile target permanent.",
    ..CardDef::BLANK
};

fn get_the_emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "Under your control" is its owner's, since the target is a permanent you own.
        ability(
            loyalty(2),
            delayed::exile_target_then_return_at_next_end_step_0,
            "+2: Exile target permanent you own. Return it to the battlefield under your control at the beginning of the next end step.",
        )
        .targets(&[targets::PERMANENT_YOU_OWN]),
        ability(loyalty(-1), lasting_rules::lasting_rule_this_turn, "\u{2212}1: Creatures can't be blocked this turn."),
        ability(
            loyalty(-8),
            get_the_emblem,
            "\u{2212}8: You get an emblem with \"Whenever you cast a spell, exile target permanent.\"",
        ),
    ],
    delayed: &[delayed_trigger(
        delayed::return_subject_to_battlefield,
        "Return it to the battlefield under your control at the beginning of the next end step.",
    )],
    lasting_rules: &[LastingRule {
        text: "Creatures can't be blocked this turn.",
        rule: LastingRuleKind::CantBeBlocked,
        applies: lasting_rules::every_creature,
    }],
    ..oracle::VENSER_THE_SOJOURNER
};

pub static EXTRA: &[&CardDef] = &[&EMBLEM];
