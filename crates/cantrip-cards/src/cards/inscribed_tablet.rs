use cantrip_api::*;
use cantrip_mechanics::{effects, library, select};
use cantrip_oracle as oracle;

/// "Reveal the top five cards of your library. Put a land card from among them into your hand and the rest on the bottom
/// of your library in a random order. If you didn't put a card into your hand this way, draw a card." (CR 701.20a, 121.1)
fn reveal_five_for_a_land_or_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let who = item.controller;
    // "A land card" (CR 205.2a): a card whose type is land as it is in the library; the shared select::LAND says so.
    let rule = select::cards(select::exactly(1)).with(select::LAND).called("land");
    let taken = library::reveal_top_select_to_hand_rest_to_bottom_in_random_order(g, who, item.object, 5, rule)?;
    if taken.is_empty() {
        effects::draw(g, item, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}, {T}").and(SACRIFICE_THIS),
        reveal_five_for_a_land_or_draw,
        "{1}, {T}, Sacrifice this artifact: Reveal the top five cards of your library. Put a land card from among them into your hand and the rest on the bottom of your library in a random order. If you didn't put a card into your hand this way, draw a card.",
    )],
    ..oracle::INSCRIBED_TABLET
};
