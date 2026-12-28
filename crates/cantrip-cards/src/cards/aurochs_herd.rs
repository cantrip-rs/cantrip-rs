use cantrip_api::*;
use cantrip_mechanics::{effects, library, select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for an Aurochs card?",
    "Reveal it, put it into your hand, then shuffle",
    "Search",
    "Don't search",
);

const AUROCHS_CARD: Selection = Selection::of(select::up_to(1), &[select::subtype_card(Subtype::Aurochs)]).called("Aurochs");

/// "When this creature enters, you may search your library for an Aurochs card, reveal it, put it into your hand, then shuffle"
/// (CR 701.23): asked first; declining looks at nothing and shuffles nothing.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::may_search_to_hand(g, item, &ASK, AUROCHS_CARD)
}

/// "Whenever this creature attacks, it gets +1/+0 until end of turn for each other attacking Aurochs" (CR 608.2h, 611.2c).
fn grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::source_gets_plus_one_for_each_other_attacking_subtype(g, item, Subtype::Aurochs)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, search, "When this creature enters, you may search your library for an Aurochs card, reveal it, put it into your hand, then shuffle."),
        triggered(triggers::THIS_ATTACKS, grow, "Whenever this creature attacks, it gets +1/+0 until end of turn for each other attacking Aurochs."),
    ],
    ..oracle::AUROCHS_HERD
};
