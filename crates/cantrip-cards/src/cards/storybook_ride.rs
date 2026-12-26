use cantrip_api::*;
use cantrip_mechanics::{attractions, delayed, library, triggers};
use cantrip_oracle as oracle;

/// "Visit — Exile the top X cards of your library, where X is the number of Attractions you've visited this turn (including this
/// one). You may play those cards this turn" (CR 701.52a, 305.1, 514.2): X is counted as the visit resolves, each Attraction visited
/// this turn once however often (`attractions::visited_this_turn`), and the cards are exiled with the grant to play them, a land among
/// them included, until the cleanup step. They are linked to Storybook Ride (CR 607.2a) for the delayed ability's "if", and the
/// delayed ability carries them to the next end step.
fn exile_x_play_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = attractions::visited_this_turn(g.history(), item.controller);
    let exiled = library::exile_top_play_this_turn(g, item.controller, x);
    g.link_exiled(&exiled, g.linked(item));
    delayed::at_next_end_step_about(g, item, 0, &exiled);
    Ok(())
}

/// "At the beginning of the next end step, if any of those cards remain exiled, put them on the bottom of your library in any
/// order" (CR 603.4, 603.7c, 401.4): nothing triggers once every card has been played. As it resolves it takes the cards it carries
/// that are still the cards they were and still in exile (a card that was played has left exile, CR 400.7), each owner's ordered by
/// `put_on_owners_libraries`.
fn bottom_those_still_exiled(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = library::still_exiled(g, g.event_objects(item));
    library::put_on_owners_libraries(g, item.object, &cards, LibraryPlace::Bottom)
}

pub static CARD: CardDef = CardDef {
    abilities: &[attractions::visit(
        exile_x_play_this_turn,
        "Visit — Exile the top X cards of your library, where X is the number of Attractions you've visited this turn (including this one). You may play those cards this turn.",
    )],
    delayed: &[delayed_trigger(
        bottom_those_still_exiled,
        "At the beginning of the next end step, if any of those cards remain exiled, put them on the bottom of your library in any order.",
    )
    .condition(triggers::a_card_is_exiled_with_this)],
    ..oracle::STORYBOOK_RIDE
};
