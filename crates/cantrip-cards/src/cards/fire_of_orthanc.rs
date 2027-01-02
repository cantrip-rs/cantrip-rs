use cantrip_api::*;
use cantrip_mechanics::{destroy_target, lasting_rules, targets};
use cantrip_oracle as oracle;

/// "Destroy target artifact or land. Creatures without flying can't block this turn." (CR 701.8a, 509.1b, 611.2c): the
/// destruction first, then the lasting rule, which starts only if the spell was not countered by having no legal target (CR 608.2b).
fn destroy_then_creatures_without_flying_cant_block(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    destroy_target(g, item, 0);
    g.end_sentence();
    lasting_rules::lasting_rule_this_turn(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_OR_LAND], destroy_then_creatures_without_flying_cant_block),
    lasting_rules: &[LastingRule {
        text: "Creatures without flying can't block this turn.",
        rule: LastingRuleKind::CantBlock,
        applies: lasting_rules::creatures_without_flying,
    }],
    ..oracle::FIRE_OF_ORTHANC
};
