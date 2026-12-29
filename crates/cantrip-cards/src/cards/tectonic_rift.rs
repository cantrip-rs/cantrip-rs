use cantrip_api::*;
use cantrip_mechanics::{effects, lasting_rules, targets};
use cantrip_oracle as oracle;

/// "Destroy target land. Creatures without flying can't block this turn." (CR 701.8a, 509.1b, 611.2c): the land is destroyed, then the
/// lasting rule begins for the creatures without flying.
fn destroy_target_land_then_creatures_without_flying_cant_block(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_first_target(g, item)?;
    g.end_sentence();
    lasting_rules::lasting_rule_this_turn(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::LAND], destroy_target_land_then_creatures_without_flying_cant_block),
    lasting_rules: &[LastingRule {
        text: "Creatures without flying can't block this turn.",
        rule: LastingRuleKind::CantBlock,
        applies: lasting_rules::creatures_without_flying,
    }],
    ..oracle::TECTONIC_RIFT
};
