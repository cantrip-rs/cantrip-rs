use cantrip_api::*;
use cantrip_mechanics::{echo, effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, it deals 4 damage to each other creature" (CR 120.3): the source is never one of them, and all
/// the damage is dealt at once.
fn four_damage_to_each_other_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let source = item.object;
    effects::damage_each_creature_where(g, item, 4, move |_, id| id != source);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        echo!(cost("{4}{R}{R}"), "Echo {4}{R}{R} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)"),
        triggered(triggers::THIS_ENTERS, four_damage_to_each_other_creature, "When this creature enters, it deals 4 damage to each other creature."),
    ],
    ..oracle::CRATER_HELLION
};
