use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Draw a card, then you gain life equal to the number of cards in your hand." (CR 121.1, 119.3): the cards are counted once the
/// draw is done (CR 608.2c), the card drawn among them; no life is gained for an empty hand.
fn draw_then_gain_life_equal_to_cards_in_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    g.draw(you, 1);
    g.end_sentence();
    let cards = g.state().zone(Zone::hand(you)).len() as i32;
    g.gain_life(you, cards);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], draw_then_gain_life_equal_to_cards_in_hand), ..oracle::UNION_OF_THE_THIRD_PATH };
