use cantrip_api::*;
use cantrip_mechanics::{effects, lasting_rules, targets};
use cantrip_oracle as oracle;

static MODAL: ModalDef = modes(&[
    mode(effects::destroy_first_target, "Destroy target artifact.").targets(&[targets::ARTIFACT]),
    mode(lasting_rules::lasting_rule_this_turn, "Creatures without flying can't block this turn."),
]);

pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    lasting_rules: &[LastingRule {
        text: "Creatures without flying can't block this turn.",
        rule: LastingRuleKind::CantBlock,
        applies: lasting_rules::creatures_without_flying,
    }],
    ..oracle::DESTRUCTIVE_TAMPERING
};
