use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Search your library for up to two basic land cards, put them onto the battlefield, then shuffle." (CR 701.23, 701.24):
/// fewer may be found, or none (CR 701.23b), and they enter untapped.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_battlefield(g, item.controller, item.object, select::basic_land_cards(select::up_to(2)), false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    // As an additional cost to cast this spell, sacrifice a land.
    additional_cost: Some(Cost::sacrifice(1, cantrip_mechanics::targets::filters::land)),
    ..oracle::HARROW
};
