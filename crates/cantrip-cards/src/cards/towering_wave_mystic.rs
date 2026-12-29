use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Target player mills that many cards" (CR 701.17a): as many as the damage the trigger carries.
fn target_player_mills_that_many(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = targets::player(g, item, 0) {
        g.mill(player, item.data[0]);
    }
    Ok(())
}

/// "Whenever this creature deals damage, target player mills that many cards." (CR 120.2, 510.2, 701.17a): damage to anything, in
/// combat or not; one trigger for all the damage it deals at the same time, its sum the number of cards.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(when(EventMask::DAMAGE, triggers::this_deals_damage), target_player_mills_that_many,
        "Whenever this creature deals damage, target player mills that many cards.").targets(&[targets::PLAYER]).sums_per_subject()],
    ..oracle::TOWERING_WAVE_MYSTIC
};
