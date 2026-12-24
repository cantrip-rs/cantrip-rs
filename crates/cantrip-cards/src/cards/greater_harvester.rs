use cantrip_api::*;
use cantrip_mechanics::sacrifice_chosen;
use cantrip_mechanics::triggers::{DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT, YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, sacrifice a permanent" (CR 701.21a): the controller chooses any permanent they control,
/// including this creature.
fn controller_sacrifices_a_permanent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = item.controller;
    sacrifice_chosen(g, player, item.object, 1, |_| true).map(drop)
}

/// "That player sacrifices two permanents of their choice" (CR 701.21a): the player this creature dealt combat damage to (the
/// trigger's subject). With fewer than two permanents they sacrifice what they have.
fn damaged_player_sacrifices_two_permanents(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    sacrifice_chosen(g, player, item.object, 2, |_| true).map(drop)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            YOUR_UPKEEP,
            controller_sacrifices_a_permanent,
            "At the beginning of your upkeep, sacrifice a permanent.",
        ),
        triggered(
            DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            damaged_player_sacrifices_two_permanents,
            "Whenever this creature deals combat damage to a player, that player sacrifices two permanents of their choice.",
        ),
    ],
    ..oracle::GREATER_HARVESTER
};
