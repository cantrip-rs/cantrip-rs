use cantrip_api::*;
use cantrip_mechanics::{effects, hand};
use cantrip_oracle as oracle;

/// "Reveal any number of white cards in your hand. You gain 2 life for each card revealed this way" (CR 701.20a, 119.3).
fn reveal_white_cards_for_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let revealed = hand::reveal_any_number_of_color(g, item, Color::White)?;
    g.end_sentence();
    effects::gain_life(g, item, 2 * revealed)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{W}").and(TAP),
        reveal_white_cards_for_life,
        "{2}{W}, {T}: Reveal any number of white cards in your hand. You gain 2 life for each card revealed this way.",
    )],
    ..oracle::JASMINE_SEER
};
