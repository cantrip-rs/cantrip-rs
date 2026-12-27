use cantrip_api::*;
use cantrip_mechanics::{lands::sub, library, select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for an Aura or Shrine card?",
    "Reveal it and put it into your hand, then shuffle",
    "Search",
    "Don't search",
);

const AURA_OR_SHRINE_CARD: Selection = Selection::of(
    select::up_to(1),
    &[select::subtype_card_of_either::<{ sub(Subtype::Aura) }, { sub(Subtype::Shrine) }>()],
)
.called("Aura or Shrine");

/// "You may search your library for an Aura or Shrine card, reveal it, put it into your hand, then shuffle" (CR 701.23).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::may_search_to_hand(g, item, &ASK, AURA_OR_SHRINE_CARD)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        search,
        "When this creature enters, you may search your library for an Aura or Shrine card, reveal it, put it into your hand, then shuffle.",
    )],
    ..oracle::SHRINE_STEWARD
};
