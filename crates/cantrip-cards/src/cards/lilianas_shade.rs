use cantrip_api::*;
use cantrip_mechanics::{effects, library, select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for a Swamp card?",
    "Reveal it and put it into your hand, then shuffle",
    "Search",
    "Don't search",
);

const SWAMP_CARD: Selection = Selection::of(select::up_to(1), &[select::subtype_card(Subtype::Swamp)]).called("Swamp");

/// "You may search your library for a Swamp card, reveal it, put it into your hand, then shuffle" (CR 701.23). "Swamp" is read
/// through this card's words (CR 612.2), and a nonbasic Swamp will do.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::may_search_to_hand(g, item, &ASK, SWAMP_CARD)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            search,
            "When this creature enters, you may search your library for a Swamp card, reveal it, put it into your hand, then shuffle.",
        ),
        ability(cost("{B}"), effects::this_gets::<1, 1>, "{B}: This creature gets +1/+1 until end of turn."),
    ],
    ..oracle::LILIANAS_SHADE
};
