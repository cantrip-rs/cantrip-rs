use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

/// "You gain 2 life for each card in your graveyard, then shuffle your graveyard into your library" (CR 119.3, 701.24c): the
/// count is taken before the graveyard moves, so the life is gained for the cards it held.
fn gain_two_for_each_card_in_graveyard_then_shuffle_it_into_library(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let count = g.state().graveyard_cards(you).count() as i32;
    g.gain_life(you, 2 * count);
    g.end_sentence();
    library::shuffle_graveyard_into_library(g, you);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], gain_two_for_each_card_in_graveyard_then_shuffle_it_into_library),
    ..oracle::ARCHANGELS_LIGHT
};
