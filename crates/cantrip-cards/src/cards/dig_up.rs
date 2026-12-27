use cantrip_api::*;
use cantrip_mechanics::{cleave, library, select};
use cantrip_oracle as oracle;

/// "Search your library for a [basic land] card, [reveal it,] put it into your hand, then shuffle" (CR 701.23). Cast for its
/// cleave cost (CR 702.148a) the bracketed words are gone: any card, found unrevealed. Otherwise a basic land card, revealed.
/// The library is shuffled either way (CR 701.24). Judged as the spell resolves.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if cleave::cleaved(g, item.object) {
        library::find_to_hand(g, item.controller, item.object, select::CARD, false)?;
    } else {
        library::find_to_hand(g, item.controller, item.object, select::BASIC_LAND_CARD, true)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], search),
    ways: &[cleave::way(mana("{1}{B}{B}{G}"), "Cleave {1}{B}{B}{G}")],
    ..oracle::DIG_UP
};
