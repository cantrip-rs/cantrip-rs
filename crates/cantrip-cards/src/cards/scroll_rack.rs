use cantrip_api::*;
use cantrip_mechanics::{choose, effects, library, select, top_of_library};
use cantrip_oracle as oracle;

/// "Exile any number of cards from your hand face down. Put that many cards from the top of your library into your hand. Then look at the
/// exiled cards and put them on top of your library in any order" (CR 406.3, 401.4): as many as were exiled, or as many as the library
/// holds, and it is not a draw (the ruling). Only cards still in exile go back.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let hand = g.state().zone(Zone::hand(you)).to_vec();
    let chosen = choose::select(g, you, item.object, Purpose::Exile, hand, select::Selection::of(select::ANY_NUMBER, &[]))?;
    let mut exiled = Vec::new();
    let count = effects::moved_this_way(g, &chosen, |g| exiled = g.exile_face_down(&chosen, None)).len();
    g.end_sentence();
    let top = top_of_library(g, you, count);
    g.return_to_hand(&top);
    g.end_sentence();
    let exiled = library::still_exiled(g, &exiled);
    g.look_at(you, &exiled);
    let order = library::ask_library_order(g, you, item.object, &exiled, DestinationKind::LibraryTop)?;
    g.put_into_library(&order, LibraryPlace::Top);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}").and(TAP),
        effect,
        "{1}, {T}: Exile any number of cards from your hand face down. Put that many cards from the top of your library into your hand. Then look at the exiled cards and put them on top of your library in any order.",
    )],
    ..oracle::SCROLL_RACK
};
