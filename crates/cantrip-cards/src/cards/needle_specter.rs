use cantrip_api::*;
use cantrip_mechanics::{discard_chosen, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player, that player discards that many cards." (CR 510.2, 701.9a).
fn player_discards_that_many(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    discard_chosen(g, player, item.object, item.matched_damage_amount())?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        player_discards_that_many,
        "Whenever this creature deals combat damage to a player, that player discards that many cards.",
    )
    .damage_amount()],
    ..oracle::NEEDLE_SPECTER
};
