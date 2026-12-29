use cantrip_api::*;
use cantrip_mechanics::{greatest_power, library, select};
use cantrip_oracle as oracle;

/// "Search your library for up to X basic land cards, where X is the greatest power among creatures you control. Put those
/// cards onto the battlefield tapped, then shuffle." (CR 701.23, 608.2h): X is read as this resolves, a negative greatest
/// power or no creature being 0 (CR 107.1b); the library is searched and shuffled even then.
fn traverse(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = greatest_power::among_creatures_you_control(g, item.controller).max(0) as u32;
    library::find_to_battlefield(g, item.controller, item.object, select::basic_land_cards(select::up_to(x)), true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], traverse), ..oracle::TRAVERSE_THE_OUTLANDS };
