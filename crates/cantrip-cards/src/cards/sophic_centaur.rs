use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, effects};
use cantrip_oracle as oracle;

/// "You gain 2 life for each card in your hand" (CR 119.3, 608.2h): counted as the ability resolves.
fn gain_two_life_for_each_card_in_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = cards_in_hand(g, item.controller) as i32;
    effects::gain_life(g, item, 2 * cards)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{G}{G}").and(TAP).and(discard_cards(1)),
        gain_two_life_for_each_card_in_hand,
        "{2}{G}{G}, {T}, Discard a card: You gain 2 life for each card in your hand.",
    )],
    ..oracle::SOPHIC_CENTAUR
};
