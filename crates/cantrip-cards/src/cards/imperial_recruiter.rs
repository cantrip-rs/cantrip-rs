use cantrip_api::*;
use cantrip_mechanics::library::find_to_hand;
use cantrip_mechanics::select;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "When this creature enters, search your library for a creature card with power 2 or less, reveal it, put it into your
/// hand, then shuffle" (CR 701.23). Not a "may": the search happens, and a search that finds nothing is no fault (CR 701.23b).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    find_to_hand(g, item.controller, item.object, select::CREATURE_CARD.with(select::power_at_most(2)), true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        search,
        "When this creature enters, search your library for a creature card with power 2 or less, reveal it, put it into your hand, then shuffle.",
    )],
    ..oracle::IMPERIAL_RECRUITER
};
