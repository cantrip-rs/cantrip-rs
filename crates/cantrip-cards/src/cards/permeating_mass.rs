use cantrip_api::*;
use cantrip_mechanics::triggers::DEALS_COMBAT_DAMAGE_TO_A_CREATURE;
use cantrip_mechanics::{copy, targets};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a creature, that creature becomes a copy of this creature." (CR 510.2,
/// 707.2, 611.2c): the creature it damaged (the trigger's subject) takes this creature's copiable values for good; nothing if
/// that creature has left the battlefield (CR 400.7).
fn that_creature_becomes_a_copy_of_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(creature) = item.subject
        && targets::permanent(g, creature)
    {
        let values = g.copiable_values(item.object);
        copy::become_copies(g, item.object, &[creature], values, values, Duration::Indefinite);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_A_CREATURE,
        that_creature_becomes_a_copy_of_this,
        "Whenever this creature deals combat damage to a creature, that creature becomes a copy of this creature.",
    )],
    ..oracle::PERMEATING_MASS
};
