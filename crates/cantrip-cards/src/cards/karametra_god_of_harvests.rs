use cantrip_api::*;
use cantrip_mechanics::{devotion, library, lands, select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for a Forest or Plains card?",
    "Put it onto the battlefield tapped, then shuffle",
    "Search",
    "Don't search",
);

/// "A Forest or Plains card" (CR 205.3i, 305.6): a card with either type, basic or not, which may be left unfound (CR 701.23b).
const FOREST_OR_PLAINS: Selection = Selection::of(
    select::up_to(1),
    &[select::subtype_card_of_either::<{ lands::sub(Subtype::Forest) }, { lands::sub(Subtype::Plains) }>()],
)
.called("Forest or Plains");

/// "Whenever you cast a creature spell, you may search your library for a Forest or Plains card, put it onto the battlefield tapped,
/// then shuffle" (CR 603.2, 701.23a): the search is asked when the trigger resolves, and a declined one shuffles nothing.
fn may_search_for_a_forest_or_plains_onto_the_battlefield_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if library::ask_may_search(g, item.controller, item.object, &ASK)? {
        library::find_to_battlefield(g, item.controller, item.object, FOREST_OR_PLAINS, true)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[devotion::not_a_creature_below::<{ (1 << Color::Green as u8) | (1 << Color::White as u8) }, 7>(
        "As long as your devotion to green and white is less than seven, Karametra isn't a creature.",
    )],
    abilities: &[triggered(
        triggers::CREATURE_SPELL_YOU_CAST,
        may_search_for_a_forest_or_plains_onto_the_battlefield_tapped,
        "Whenever you cast a creature spell, you may search your library for a Forest or Plains card, put it onto the battlefield tapped, then shuffle.",
    )],
    ..oracle::KARAMETRA_GOD_OF_HARVESTS
};
