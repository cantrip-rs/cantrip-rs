use cantrip_api::*;
use cantrip_mechanics::hand;
use cantrip_oracle as oracle;

/// "Reveal any number of white cards in your hand. You gain 2 life for each card revealed this way" (CR 701.20a, 119.3).
fn reveal_white_cards_for_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let revealed = hand::reveal_any_number_of_color(g, item, Color::White)?;
    g.end_sentence();
    g.gain_life(item.controller, 2 * revealed);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], reveal_white_cards_for_life), ..oracle::SCENT_OF_JASMINE };
