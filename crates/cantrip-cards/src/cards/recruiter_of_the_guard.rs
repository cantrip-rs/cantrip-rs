use cantrip_api::*;
use cantrip_mechanics::{library, select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for a creature card with toughness 2 or less?",
    "Reveal it and put it into your hand, then shuffle",
    "Search",
    "Don't search",
);

/// "With toughness 2 or less" (CR 208.1), as the card is in the library.
fn toughness_two_or_less(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).toughness.is_some_and(|toughness| toughness <= 2))
}

const SMALL_CREATURE_CARD: Selection = Selection::of(
    select::up_to(1),
    &[select::CREATURE, select::part(&(toughness_two_or_less as SelectFn), 0, "")],
)
.called("toughness 2 or less creature");

/// "You may search your library for a creature card with toughness 2 or less, reveal it, put it into your hand, then shuffle"
/// (CR 701.23).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::may_search_to_hand(g, item, &ASK, SMALL_CREATURE_CARD)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        search,
        "When this creature enters, you may search your library for a creature card with toughness 2 or less, reveal it, put it into your hand, then shuffle.",
    )],
    ..oracle::RECRUITER_OF_THE_GUARD
};
