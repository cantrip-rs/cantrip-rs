use cantrip_api::*;
use cantrip_mechanics::{lasting_rules, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a spell, creatures you control can't be the targets of spells or abilities your opponents control this
/// turn." (CR 115.4, 611.2c): a rule of the game about the creatures you control each time it is read, no hexproof they gain.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_A_SPELL,
        lasting_rules::lasting_rule_this_turn,
        "Whenever you cast a spell, creatures you control can't be the targets of spells or abilities your opponents control this turn.",
    )],
    lasting_rules: &[LastingRule {
        text: "Creatures you control can't be the targets of spells or abilities your opponents control this turn.",
        rule: LastingRuleKind::CantBeTargetedByOpponents,
        applies: lasting_rules::creatures_you_control,
    }],
    ..oracle::VEILSTONE_AMULET
};
