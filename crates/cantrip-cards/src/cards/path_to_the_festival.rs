use cantrip_api::*;
use cantrip_mechanics::{domain, effects, flashback, lands};
use cantrip_oracle as oracle;

/// "Search your library for a basic land card, put that card onto the battlefield tapped, then shuffle. Then if there are three or more
/// basic land types among lands you control, scry 1" (CR 701.23, 701.22a, 305.6): the types are counted with the land that entered.
fn fetch_a_land_then_scry(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::search_basic_land_to_battlefield(g, item.controller, item.object, true)?;
    if domain::count(g, item.controller) >= 3 {
        effects::scry(g, item, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], fetch_a_land_then_scry),
    ways: &[flashback::way(cost("{4}{G}"), "Flashback {4}{G} (You may cast this card from your graveyard for its flashback cost. Then exile it.)")],
    ..oracle::PATH_TO_THE_FESTIVAL
};
