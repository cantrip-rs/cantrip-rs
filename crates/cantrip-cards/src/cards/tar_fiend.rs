use cantrip_api::*;
use cantrip_mechanics::{devour, discard_chosen, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, target player discards a card for each creature it devoured." The count is the sacrifices its
/// devour made (`devour::devoured`), read when the trigger resolves (CR 702.82a).
fn target_player_discards_a_card_for_each_devoured(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let devoured = devour::devoured(&*g, item);
    if let Some(player) = targets::player(g, item, 0) {
        discard_chosen(g, player, item.object, devoured)?;
    }
    Ok(())
}

/// "Devour 2" (CR 702.82a) and the enters trigger above, aimed at any player.
pub static CARD: CardDef = CardDef {
    enters: Some(devour::creatures::<2>),
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        target_player_discards_a_card_for_each_devoured,
        "When this creature enters, target player discards a card for each creature it devoured.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::TAR_FIEND
};
