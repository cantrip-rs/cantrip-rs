use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "It deals 3 damage to each other creature" (CR 120.3): never the source, and all the damage is dealt at once.
fn three_damage_to_each_other_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature_where(g, item, 3, |_, id| id != item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        three_damage_to_each_other_creature,
        "When this creature enters, it deals 3 damage to each other creature.",
    )],
    ..oracle::CHAOS_MAW
};
