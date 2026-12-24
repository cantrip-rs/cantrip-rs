use cantrip_api::*;
use cantrip_mechanics::{library, renown, select};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for an Equipment card?",
    "Reveal it and put it into your hand, then shuffle",
    "Search",
    "Don't search",
);

/// "When this creature becomes renowned" (CR 702.112b, 603.2).
fn this_becomes_renowned(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Renowned { permanent, .. } if *permanent == source => Fired::PLAIN,
        _ => None,
    }
}

/// "You may search your library for an Equipment card, reveal it, put it into your hand, then shuffle" (CR 701.23): asked first;
/// declining skips the search and the shuffle.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if library::ask_may_search(g, item.controller, item.object, &ASK)? {
        library::find_to_hand(g, item.controller, item.object, select::EQUIPMENT_CARD, true)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        renown::renown::<1>("Renown 1 (When this creature deals combat damage to a player, if it isn't renowned, put a +1/+1 counter on it and it becomes renowned.)"),
        triggered(
            when(EventMask::RENOWNED, this_becomes_renowned),
            search,
            "When this creature becomes renowned, you may search your library for an Equipment card, reveal it, put it into your hand, then shuffle.",
        ),
    ],
    ..oracle::RELIC_SEEKER
};
