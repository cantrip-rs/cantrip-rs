use cantrip_api::*;
use cantrip_mechanics::{library, targets, triggers};
use cantrip_oracle as oracle;

/// "Target player reveals cards from the top of their library until they reveal a land card, then puts those cards into their
/// graveyard" (CR 701.20a, 400.3): the target is read first (CR 608.2b); if it is no longer a legal player the ability does nothing.
/// The revealed cards, the land included, go to that player's graveyard together.
fn target_player_reveals_until_a_land_then_puts_them_into_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = targets::player(g, item, 0) {
        library::reveal_until_a_land_into_graveyard(g, &[player]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        target_player_reveals_until_a_land_then_puts_them_into_graveyard,
        "When this creature enters, target player reveals cards from the top of their library until they reveal a land card, then puts those cards into their graveyard.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::BALUSTRADE_SPY
};
