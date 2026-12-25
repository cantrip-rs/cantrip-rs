use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, effects};
use cantrip_oracle as oracle;

/// "Draw a card if you have seven or more cards in hand." (CR 121.1): the hand is counted as the ability resolves, not as it
/// is activated.
fn draw_if_seven_or_more(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if cards_in_hand(g, item.controller) >= 7 {
        effects::draw(g, item, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}, {T}"), draw_if_seven_or_more, "{2}, {T}: Draw a card if you have seven or more cards in hand.")],
    ..oracle::SCROLL_OF_ORIGINS
};
