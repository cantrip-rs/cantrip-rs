use cantrip_api::*;
use cantrip_mechanics::lasting_rules;
use cantrip_oracle as oracle;

/// "Creatures without flying can't block this turn." (CR 509.1b, 611.2c).
pub static CARD: CardDef = CardDef {
    spell: spell(&[], lasting_rules::lasting_rule_this_turn),
    lasting_rules: &[LastingRule {
        text: "Creatures without flying can't block this turn.",
        rule: LastingRuleKind::CantBlock,
        applies: lasting_rules::creatures_without_flying,
    }],
    ..oracle::MAGMATIC_CHASM
};
