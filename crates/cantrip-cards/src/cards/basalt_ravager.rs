use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{damage_target, greatest_number_sharing_a_creature_type, targets};
use cantrip_oracle as oracle;

/// "When this creature enters, it deals X damage to any target, where X is the greatest number of creatures you control that have a
/// creature type in common." X is counted as the ability resolves; this creature counts itself while it is on the battlefield.
fn damage_equal_to_greatest_shared_creature_type(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = greatest_number_sharing_a_creature_type(g, item.controller);
    damage_target(g, item, 0, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        damage_equal_to_greatest_shared_creature_type,
        "When this creature enters, it deals X damage to any target, where X is the greatest number of creatures you control that have a creature type in common.",
    )
    .targets(&[targets::ANY])],
    ..oracle::BASALT_RAVAGER
};
