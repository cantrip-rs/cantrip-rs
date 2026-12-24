use cantrip_api::*;
use cantrip_mechanics::{cards_at_random_from_hand, triggers};
use cantrip_oracle as oracle;

/// "that player discards a card at random. If the player does, they draw a card." (CR 701.9b, 121.1, 608.2c): the damaged opponent
/// (the trigger's subject) discards one card chosen at random, and draws a card only if a card was discarded: not with an empty hand,
/// nor when an effect keeps them from discarding (CR 101.2).
fn that_player_discards_a_card_at_random_and_draws_if_they_did(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let card = cards_at_random_from_hand(g, player, 1);
    if !g.discard_at_random(&card, false).is_empty() {
        g.draw(player, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::this_deals_damage_to_opponent),
        that_player_discards_a_card_at_random_and_draws_if_they_did,
        "Whenever this creature deals damage to an opponent, that player discards a card at random. If the player does, they draw a card.",
    )],
    ..oracle::SKULLKNOCKER_OGRE
};
