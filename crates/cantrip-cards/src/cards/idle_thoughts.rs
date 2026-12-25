use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, effects};
use cantrip_oracle as oracle;

/// "Draw a card if you have no cards in hand" (CR 121.1): the hand is checked as the ability resolves, not when it is activated.
fn draw_if_no_cards_in_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if cards_in_hand(g, item.controller) == 0 {
        effects::draw_a_card(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}"), draw_if_no_cards_in_hand, "{2}: Draw a card if you have no cards in hand.")],
    ..oracle::IDLE_THOUGHTS
};
