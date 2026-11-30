use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "It deals that much damage to each creature that player controls" (CR 120.2b): the player the Dragon dealt combat damage to
/// is the trigger's subject, and "that much" is the damage it was dealt, after prevention and replacement (CR 120.4b), frozen
/// as the ability triggered (`.damage_amount()`). Each creature that player controls as the ability resolves (CR 608.2h) is
/// dealt that amount by the Dragon, all at once; it is not combat damage (the ruling). If the Dragon has left the
/// battlefield, it deals the damage as it last existed (CR 608.2h, 113.7a).
fn that_much_damage_to_each_creature_that_player_controls(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    let amount = item.matched_damage_amount();
    let hits: Vec<(ObjectId, Target, u32)> = g
        .permanents_of(player)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature))
        .map(|id| (item.object, Target::Object(id), amount))
        .collect();
    g.damage_together(&hits);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        that_much_damage_to_each_creature_that_player_controls,
        "Whenever this creature deals combat damage to a player, it deals that much damage to each creature that player controls.",
    )
    .damage_amount()],
    ..oracle::BALEFIRE_DRAGON
};
