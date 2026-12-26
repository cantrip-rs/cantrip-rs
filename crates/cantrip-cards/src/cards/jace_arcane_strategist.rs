use cantrip_api::*;
use cantrip_mechanics::{effects, lasting_rules, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_DRAW_YOUR_SECOND_CARD,
            effects::plus_one_counter_on_target,
            "Whenever you draw your second card each turn, put a +1/+1 counter on target creature you control.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
        ability(loyalty(1), effects::draw_a_card, "+1: Draw a card."),
        ability(loyalty(-7), lasting_rules::lasting_rule_this_turn, "\u{2212}7: Creatures you control can't be blocked this turn."),
    ],
    // A rule about your creatures, not an effect on the ones there when the ability resolves: it takes in a creature that comes
    // under your control later in the turn (CR 611.2c).
    lasting_rules: &[LastingRule {
        text: "Creatures you control can't be blocked this turn.",
        rule: LastingRuleKind::CantBeBlocked,
        applies: lasting_rules::creatures_you_control,
    }],
    ..oracle::JACE_ARCANE_STRATEGIST
};
