use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "it deals 1 damage to each creature that player controls" (CR 120.3): every creature the damaged player controls on the battlefield
/// as the trigger resolves takes 1 damage from this creature, all at once.
fn one_to_each_creature_that_player_controls(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    effects::damage_each_creature_that_player_controls(g, item, player, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        one_to_each_creature_that_player_controls,
        "Whenever this creature deals combat damage to a player, it deals 1 damage to each creature that player controls.",
    )],
    ..oracle::SHOCKMAW_DRAGON
};
