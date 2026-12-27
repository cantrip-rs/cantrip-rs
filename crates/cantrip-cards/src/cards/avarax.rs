use cantrip_api::*;
use cantrip_mechanics::{effects, library, select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for a card named Avarax?",
    "Reveal it and put it into your hand, then shuffle",
    "Search",
    "Don't search",
);

/// "When this creature enters, you may search your library for a card named Avarax, reveal it, put it into your hand, then
/// shuffle" (CR 701.23): asked first; declining skips the search and the shuffle. Haste is the core's, read from the card's JSON.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::may_search_for_cards_named_to_hand(g, item, &CARD, select::up_to(1), &ASK)
}

/// "{1}{R}: This creature gets +1/+0 until end of turn." (CR 613.4c)
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            search,
            "When this creature enters, you may search your library for a card named Avarax, reveal it, put it into your hand, then shuffle.",
        ),
        ability(cost("{1}{R}"), effects::pump_self::<1, 0>, "{1}{R}: This creature gets +1/+0 until end of turn."),
    ],
    ..oracle::AVARAX
};
