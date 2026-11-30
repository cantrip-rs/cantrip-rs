use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Search your library for up to two Forest cards, put them onto the battlefield, then shuffle." (CR 701.23, 701.24): any
/// cards with the land type Forest, not only ones named Forest; fewer may be found, or none (CR 701.23b); they enter
/// together and untapped before the library is shuffled.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_battlefield(g, item.controller, item.object, select::forest_cards(select::up_to(2)), false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ..oracle::SKYSHROUD_CLAIM
};
