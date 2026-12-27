use cantrip_api::*;
use cantrip_mechanics::{library, select, targets, triggers};
use cantrip_oracle as oracle;

/// "Search your library for a creature card, reveal it, then shuffle and put that card on top" (CR 701.23): a creature card may be
/// left unfound (CR 701.23b), so up to one; the card goes on top after the shuffle, so it is the next card drawn.
fn search_for_a_creature_to_top(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_top(g, item.controller, item.object, select::creature_cards(select::up_to(1)), true)?;
    Ok(())
}

/// "When this creature enters, choose one" (CR 700.2, 603.3c): the mode is chosen as the ability is put on the stack.
static MODAL: ModalDef = modes(&[
    mode(search_for_a_creature_to_top, "Search your library for a creature card, reveal it, then shuffle and put that card on top."),
    mode(library::put_first_target_on_the_bottom, "Put target noncreature permanent on the bottom of its owner's library.").targets(&[targets::NONCREATURE_PERMANENT]),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        triggers::THIS_ENTERS,
        &MODAL,
        "When this creature enters, choose one \u{2014}\n\u{2022} Search your library for a creature card, reveal it, then shuffle and put that card on top.\n\u{2022} Put target noncreature permanent on the bottom of its owner's library.",
    )],
    ..oracle::BRUTALIZER_EXARCH
};
