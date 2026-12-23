use cantrip_api::*;
use cantrip_mechanics::{boast, library, select, targets};
use cantrip_oracle as oracle;

/// "Target player searches their library for a card, then shuffles and puts that card on top." (CR 701.23) The searching player is
/// the target, not the controller; a target that has become illegal does nothing (CR 608.2b).
fn target_player_searches_for_a_card_to_top(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = targets::player(g, item, 0) {
        library::find_to_top(g, player, item.object, select::CARD, false)?;
    }
    Ok(())
}

/// "Boast — {1}{B}: Target player searches their library for a card, then shuffles and puts that card on top." (Activate only if
/// this creature attacked this turn and only once each turn.) Deathtouch comes from the oracle. The timing is `boast::ability`.
pub static CARD: CardDef = CardDef {
    abilities: &[boast::ability(
        "Boast \u{2014} {1}{B}: Target player searches their library for a card, then shuffles and puts that card on top. (Activate only if this creature attacked this turn and only once each turn.)",
        cost("{1}{B}"),
        &[targets::PLAYER],
        target_player_searches_for_a_card_to_top,
    )],
    ..oracle::VARRAGOTH_BLOODSKY_SIRE
};
