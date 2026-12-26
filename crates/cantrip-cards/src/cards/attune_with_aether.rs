use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

/// "Search your library for a basic land card, reveal it, put it into your hand, then shuffle. You get {E}{E} (two energy
/// counters)." (CR 701.23, 107.14): the card may be left unfound (CR 701.23b), and the energy is got either way.
fn search_basic_land_and_energy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::search_basic_land_to_hand(g, item.controller, item.object)?;
    g.change_energy(item.controller, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], search_basic_land_and_energy),
    ..oracle::ATTUNE_WITH_AETHER
};
