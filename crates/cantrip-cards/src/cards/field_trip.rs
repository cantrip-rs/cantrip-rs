use cantrip_api::*;
use cantrip_mechanics::{learn, library, select};
use cantrip_oracle as oracle;

/// "Search your library for a basic Forest card, put that card onto the battlefield tapped, then shuffle. Learn." (CR 701.23,
/// 701.48a): the shared `BASIC_FOREST_CARD` search that Glimpse the Core makes too, then learn as its own sentence.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_battlefield(g, item.controller, item.object, select::BASIC_FOREST_CARD, true)?;
    learn::learn(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ..oracle::FIELD_TRIP
};
