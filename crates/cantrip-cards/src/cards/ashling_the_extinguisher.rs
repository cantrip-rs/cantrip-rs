use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT;
use cantrip_oracle as oracle;

/// "The player sacrifices that creature." (CR 701.21a, 603.3d): the creature was chosen as the trigger went on the stack, from
/// those the damaged player controls (the trigger's subject). Left out when it is no longer there to be the target.
fn player_sacrifices_the_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let Some(player) = item.subject.player() else { return Ok(()) };
    g.sacrifice(player, &[creature]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        player_sacrifices_the_target,
        "Whenever Ashling deals combat damage to a player, choose target creature that player controls. The player sacrifices that creature.",
    )
    .targets(&[target(targets::creature_that_player_controls)])],
    ..oracle::ASHLING_THE_EXTINGUISHER
};
