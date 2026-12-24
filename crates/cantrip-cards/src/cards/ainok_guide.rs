use cantrip_api::*;
use cantrip_mechanics::{library, select, triggers};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on this creature" (CR 122.1a).
fn put_a_counter_on_this_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::PlusOne, 1);
    Ok(())
}

/// "Search your library for a basic land card, reveal it, then shuffle and put that card on top" (CR 701.23): the search finds
/// the card before the shuffle, and the card goes on top after it, so it is the next card drawn.
fn search_for_a_basic_land_to_top(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_top(g, item.controller, item.object, select::BASIC_LAND_CARD, true)?;
    Ok(())
}

/// "When this creature enters, choose one" (CR 700.2, 603.3c): the mode is chosen as the ability is put on the stack.
static MODAL: ModalDef = modes(&[
    mode(put_a_counter_on_this_creature, "Put a +1/+1 counter on this creature."),
    mode(
        search_for_a_basic_land_to_top,
        "Search your library for a basic land card, reveal it, then shuffle and put that card on top.",
    ),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        triggers::THIS_ENTERS,
        &MODAL,
        "When this creature enters, choose one \u{2014}\n\u{2022} Put a +1/+1 counter on this creature.\n\u{2022} Search your library for a basic land card, reveal it, then shuffle and put that card on top.",
    )],
    ..oracle::AINOK_GUIDE
};
