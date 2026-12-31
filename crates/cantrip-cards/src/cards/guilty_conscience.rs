use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "This Aura deals that much damage to that creature" (CR 120.3): the Aura is the source; a creature that has left is dealt
/// none (CR 400.7).
fn that_much_to_that_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.damage(item.object, item.subject, item.matched_damage_amount());
    Ok(())
}

/// Damage dealt at once to several things is one time the creature deals damage (CR 603.2c): one trigger with the sum.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ENCHANTED_CREATURE_DEALS_DAMAGE,
        that_much_to_that_creature,
        "Whenever enchanted creature deals damage, this Aura deals that much damage to that creature.",
    )
    .damage_amount()
    .sums_per_subject()],
    enchant: Some(targets::CREATURE),
    ..oracle::GUILTY_CONSCIENCE
};
