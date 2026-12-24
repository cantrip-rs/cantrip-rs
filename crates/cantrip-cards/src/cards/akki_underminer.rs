use cantrip_api::*;
use cantrip_mechanics::sacrifice_chosen;
use cantrip_mechanics::triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT;
use cantrip_oracle as oracle;

/// "That player sacrifices a permanent of their choice" (CR 701.21a): the player this creature dealt combat damage to (the trigger's
/// subject). Any permanent they control may be chosen; they are not asked when they control only one, and with none nothing happens.
fn damaged_player_sacrifices_a_permanent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    sacrifice_chosen(g, player, item.object, 1, |_| true).map(drop)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        damaged_player_sacrifices_a_permanent,
        "Whenever this creature deals combat damage to a player, that player sacrifices a permanent of their choice.",
    )],
    ..oracle::AKKI_UNDERMINER
};
