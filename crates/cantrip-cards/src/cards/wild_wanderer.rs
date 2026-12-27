use cantrip_api::*;
use cantrip_mechanics::{lands, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, you may search your library for a basic land card, put it onto the battlefield tapped, then
/// shuffle." (CR 603.6a, 701.23): asked first; declining skips the search and the shuffle.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::may_fetch_basic(g, item.controller, item.object, true)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        search,
        "When this creature enters, you may search your library for a basic land card, put it onto the battlefield tapped, then shuffle.",
    )],
    ..oracle::WILD_WANDERER
};
