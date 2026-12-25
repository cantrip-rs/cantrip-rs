use cantrip_api::*;
use cantrip_mechanics::{metalcraft, triggers};
use cantrip_oracle as oracle;

/// "That player mills four cards" (CR 701.17a): the player the trigger's combat damage was dealt to.
fn mill_four(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(that_player) = item.subject else { return Ok(()) };
    g.mill(that_player, 4);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
        mill_four,
        "Metalcraft — Whenever this creature deals combat damage to a player, if you control three or more artifacts, that player mills four cards.",
    )
    .condition(metalcraft)],
    ..oracle::SCREECHING_SILCAW
};
