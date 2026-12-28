use cantrip_api::*;
use cantrip_mechanics::{half_of_library_rounded_up, targets, triggers};
use cantrip_oracle as oracle;

/// "Target player mills half their library, rounded up" (CR 107.1a, 701.17a): half the library as the trigger resolves, so each of
/// two Swallowers counts what is left for it (the ruling).
fn target_player_mills_half(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = targets::player(g, item, 0) {
        let half = half_of_library_rounded_up(g, player);
        g.mill(player, half);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ATTACKS, target_player_mills_half,
        "Whenever this creature attacks, target player mills half their library, rounded up.").targets(&[targets::PLAYER])],
    ..oracle::FLEET_SWALLOWER
};
