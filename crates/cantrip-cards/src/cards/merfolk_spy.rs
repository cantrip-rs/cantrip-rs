use cantrip_api::*;
use cantrip_mechanics::{cards_at_random_from_hand, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT};
use cantrip_oracle as oracle;

/// "That player reveals a card at random from their hand" (CR 701.20a): the player the trigger fired about, the one this
/// creature dealt combat damage to, has a card chosen at random from their hand and revealed. The card stays in the hand. With
/// no card in hand nothing is revealed.
fn that_player_reveals_a_card_at_random(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let shown = cards_at_random_from_hand(g, player, 1);
    if !shown.is_empty() {
        g.reveal(player, &shown);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        that_player_reveals_a_card_at_random,
        "Whenever this creature deals combat damage to a player, that player reveals a card at random from their hand.",
    )],
    ..oracle::MERFOLK_SPY
};
