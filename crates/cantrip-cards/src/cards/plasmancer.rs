use cantrip_api::*;
use cantrip_mechanics::{library, select, triggers};
use cantrip_oracle as oracle;

const BASIC_SWAMP_CARD: Selection = Selection::of(
    select::up_to(1),
    &[select::basic_land_of_type(Subtype::Swamp)],
)
.called("basic Swamp");

/// "Search your library for a basic Swamp card, reveal it, put it into your hand, then shuffle" (CR 701.23). Not a "may": the
/// library is searched and shuffled even when nothing is found. "Swamp" is read through this card's words (CR 612.2).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_hand(g, item.controller, item.object, BASIC_SWAMP_CARD, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "Dynastic Advisor" is an ability word (CR 207.2c): it labels the ability and has no rules meaning.
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        search,
        "Dynastic Advisor — When this creature enters, search your library for a basic Swamp card, reveal it, put it into your hand, then shuffle.",
    )],
    ..oracle::PLASMANCER
};
