use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, effects};
use cantrip_oracle as oracle;

/// "You gain 2 life for each card in your hand." (CR 119.3, 608.2c): counted as the spell resolves, when the spell is no longer
/// in the hand.
fn gain_2_life_for_each_card_in_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = cards_in_hand(g, item.controller) as i32;
    effects::gain_life(g, item, 2 * cards)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], gain_2_life_for_each_card_in_hand),
    ..oracle::PRESENCE_OF_THE_WISE
};
