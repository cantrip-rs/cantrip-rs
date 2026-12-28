use cantrip_api::*;
use cantrip_mechanics::{effects, library, select, targets};
use cantrip_oracle as oracle;

/// "Destroy target land. Search your library for a Forest card, put that card onto the battlefield tapped, then shuffle."
/// (CR 701.8a, 701.23, 701.24): the search follows when the
/// land is not destroyed because it is indestructible; with its only target illegal the spell does nothing at all (CR 608.2b).
fn destroy_then_search_forest_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_first_target(g, item)?;
    library::find_to_battlefield(g, item.controller, item.object, select::FOREST_CARD, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::LAND], destroy_then_search_forest_tapped),
    ..oracle::MWONVULI_ACID_MOSS
};
