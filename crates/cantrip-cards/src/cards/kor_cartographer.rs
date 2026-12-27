use cantrip_api::*;
use cantrip_mechanics::{lands, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, you may search your library for a Plains card, put it onto the battlefield tapped, then shuffle."
/// (CR 603.6a, 701.23): asked first; declining skips the search and the shuffle.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::may_search_for_a_plains_tapped(g, item)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        search,
        "When this creature enters, you may search your library for a Plains card, put it onto the battlefield tapped, then shuffle.",
    )],
    ..oracle::KOR_CARTOGRAPHER
};
