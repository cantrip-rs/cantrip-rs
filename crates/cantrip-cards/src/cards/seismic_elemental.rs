use cantrip_api::*;
use cantrip_mechanics::{lasting_rules, triggers};
use cantrip_oracle as oracle;

/// A creature that enters later in the turn, or loses flying later, can't block either (the ruling, CR 611.2c).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        lasting_rules::lasting_rule_this_turn,
        "When this creature enters, creatures without flying can't block this turn.",
    )],
    lasting_rules: &[LastingRule {
        text: "Creatures without flying can't block this turn.",
        rule: LastingRuleKind::CantBlock,
        applies: lasting_rules::creatures_without_flying,
    }],
    ..oracle::SEISMIC_ELEMENTAL
};
