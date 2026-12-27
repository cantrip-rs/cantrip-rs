use cantrip_api::*;
use cantrip_mechanics::{library, select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for a creature card with defender?",
    "Reveal it and put it into your hand, then shuffle",
    "Search",
    "Don't search",
);

/// "With defender" (CR 702.3a), as the card is in the library.
fn has_defender(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).has(Keyword::Defender))
}

const DEFENDER_CARD: Selection = Selection::of(
    select::up_to(1),
    &[select::CREATURE, select::part(&(has_defender as SelectFn), 0, "")],
)
.called("defender creature");

/// "You may search your library for a creature card with defender, reveal it, put it into your hand, then shuffle" (CR 701.23).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::may_search_to_hand(g, item, &ASK, DEFENDER_CARD)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        search,
        "When this creature enters, you may search your library for a creature card with defender, reveal it, put it into your hand, then shuffle.",
    )],
    ..oracle::SHIELD_WALL_SENTINEL
};
