use cantrip_api::*;
use cantrip_mechanics::{library, select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for an artifact creature card?",
    "Reveal it and put it into your hand, then shuffle",
    "Search",
    "Don't search",
);

const ARTIFACT_CREATURE_CARD: Selection = Selection::of(
    select::up_to(1),
    &[select::ARTIFACT, select::CREATURE],
)
.called("artifact creature");

/// "You may search your library for an artifact creature card, reveal it, put it into your hand, then shuffle" (CR 701.23). The
/// card is both types.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::may_search_to_hand(g, item, &ASK, ARTIFACT_CREATURE_CARD)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        search,
        "When this creature enters, you may search your library for an artifact creature card, reveal it, put it into your hand, then shuffle.",
    )],
    ..oracle::SPHINX_SUMMONER
};
