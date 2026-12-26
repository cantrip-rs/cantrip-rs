use cantrip_api::*;
use cantrip_mechanics::{attacking_creatures, damage_target, kicker, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{2}{R}")),
    abilities: &[triggered(THIS_ENTERS, damage_to_target_equal_to_attacking_creatures, "When this creature enters, if it was kicked, it deals X damage to any target, where X is the number of attacking creatures.")
        .targets(&[targets::ANY])
        .condition(kicker::was_kicked)],
    ..oracle::CLEAVING_SKYRIDER
};

/// "It deals X damage to any target, where X is the number of attacking creatures" (CR 120.3): X is counted as the trigger resolves.
fn damage_to_target_equal_to_attacking_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = attacking_creatures(&*g) as u32;
    damage_target(g, item, 0, x);
    Ok(())
}
