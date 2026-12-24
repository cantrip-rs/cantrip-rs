use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{cards_at_random_from_hand, damage_target, hand, targets};
use cantrip_oracle as oracle;

/// "When this creature enters, discard a card at random. If you discard a creature card this way, this creature deals damage equal to
/// that card's power to target player or planeswalker" (CR 701.9b, 120.3): the card is read where the discard put it, whether that was
/// the graveyard or, by a replacement, elsewhere (CR 701.9c), and a power of 0 or less deals nothing (CR 107.1b, 120.8).
fn discard_at_random_then_damage_by_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let chosen = cards_at_random_from_hand(g, item.controller, 1);
    let Some(card) = g.discard_together(&chosen).first().and_then(|&card| hand::discarded_chars(&*g, card)) else { return Ok(()) };
    if card.is(CardType::Creature) {
        damage_target(g, item, 0, card.power.unwrap_or(0).max(0) as u32);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        discard_at_random_then_damage_by_its_power,
        "When this creature enters, discard a card at random. If you discard a creature card this way, this creature deals damage equal to that card's power to target player or planeswalker.",
    )
    .targets(&[targets::PLAYER_OR_PLANESWALKER])],
    ..oracle::CRAGGANWICK_CREMATOR
};
