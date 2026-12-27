use cantrip_api::*;
use cantrip_mechanics::{library, select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for an artifact card with mana value 6 or greater?",
    "Reveal it and put it into your hand, then shuffle",
    "Search",
    "Don't search",
);

const ARTIFACT_TO_FIND: Selection = Selection::of(
    select::up_to(1),
    &[select::ARTIFACT, select::mana_value_at_least(6)],
)
.called("mana value 6 or greater artifact");

/// "You may search your library for an artifact card with mana value 6 or greater, reveal it, put it into your hand, then
/// shuffle" (CR 701.23).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::may_search_to_hand(g, item, &ASK, ARTIFACT_TO_FIND)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        search,
        "When this creature enters, you may search your library for an artifact card with mana value 6 or greater, reveal it, put it into your hand, then shuffle.",
    )],
    ..oracle::TREASURE_MAGE
};
