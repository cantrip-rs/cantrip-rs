use cantrip_api::*;
use cantrip_mechanics::{hand, triggers};
use cantrip_oracle as oracle;

/// "that player reveals their hand. You choose a card from it. That player exiles that card." (CR 701.13, 701.9a, 608.2c): the
/// damaged player (the trigger's subject) reveals their hand, you choose any card from it, and that card is exiled. An empty hand
/// has nothing to reveal or choose, so nothing is exiled.
fn that_player_reveals_their_hand_and_exiles_a_card_you_choose(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    hand::exile_chosen_from_revealed_hand_of_kind(g, item, player, "", |_, _| true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
        that_player_reveals_their_hand_and_exiles_a_card_you_choose,
        "Whenever this creature deals combat damage to a player, that player reveals their hand. You choose a card from it. That player exiles that card.",
    )],
    ..oracle::GHASTLORD_OF_FUGUE
};
