use cantrip_api::*;
use cantrip_mechanics::{library, lands_you_control, select};
use cantrip_oracle as oracle;

/// "Search your library for up to X basic land cards, where X is the number of lands you control, put them onto the
/// battlefield tapped, then shuffle." (CR 701.23, 608.2c): X is the number of lands its controller controls as it resolves,
/// lands the other players control not counting; the library is searched and shuffled even when X is 0.
fn search_for_a_basic_land_per_land_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = lands_you_control(g, item.controller) as u32;
    library::find_to_battlefield(g, item.controller, item.object, select::basic_land_cards(select::up_to(x)), true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], search_for_a_basic_land_per_land_you_control),
    ..oracle::BOUNDLESS_REALMS
};
