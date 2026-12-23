use cantrip_api::*;
use cantrip_mechanics::{cards_at_random_from_hand, effects, triggers};
use cantrip_oracle as oracle;

/// "that player discards a card at random. If the player can't, you draw a card." (CR 701.9b, 608.2c): the damaged player
/// (the trigger's subject) discards one card chosen at random, and you draw a card if none was discarded: their hand is empty, or
/// an effect keeps them from discarding (CR 101.2).
fn that_player_discards_a_card_at_random_or_you_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let card = cards_at_random_from_hand(g, player, 1);
    if g.discard_at_random(&card, false).is_empty() {
        effects::draw(g, item, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
        that_player_discards_a_card_at_random_or_you_draw,
        "Whenever Urgoros deals combat damage to a player, that player discards a card at random. If the player can't, you draw a card.",
    )],
    ..oracle::URGOROS_THE_EMPTY_ONE
};
