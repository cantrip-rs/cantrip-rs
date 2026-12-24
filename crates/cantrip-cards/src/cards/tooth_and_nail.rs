use cantrip_api::*;
use cantrip_mechanics::{entwine, hand, library, select};
use cantrip_oracle as oracle;

/// "Search your library for up to two creature cards, reveal them, put them into your hand, then shuffle." (CR 701.23a, 701.20a)
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_hand(g, item.controller, item.object, select::creature_cards(select::up_to(2)), true)?;
    Ok(())
}

/// Entwined, the search comes first (CR 702.42b), so the cards it found are in the hand the second mode puts from.
static MODAL: ModalDef = entwine::modal(&[
    mode(search, "Search your library for up to two creature cards, reveal them, put them into your hand, then shuffle."),
    mode(hand::put_up_to_creature_cards_onto_battlefield::<2>, "Put up to two creature cards from your hand onto the battlefield."),
]);

/// "Entwine {2}" (CR 702.42a).
pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    optional_cost: Some(entwine::cost(cost("{2}"))),
    labels: &["Cast without entwine (choose one)", "Entwine {2} (choose both)"],
    ..oracle::TOOTH_AND_NAIL
};
