use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for a card named Screaming Seahawk?",
    "Reveal it and put it into your hand, then shuffle",
    "Search",
    "Don't search",
);

/// "You may search your library for a card named Screaming Seahawk, reveal it, put it into your hand, then shuffle" (CR
/// 701.23). The card is named by its own printed name, so the search finds a copy of this card; the "may" is asked first.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let card = g.card_id(&CARD);
    library::may_search_named_to_hand(g, item.controller, item.object, card, &ASK)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        search,
        "When this creature enters, you may search your library for a card named Screaming Seahawk, reveal it, put it into your hand, then shuffle.",
    )],
    ..oracle::SCREAMING_SEAHAWK
};
