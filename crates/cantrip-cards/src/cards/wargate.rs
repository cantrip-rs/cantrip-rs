use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Search your library for a permanent card with mana value X or less, put it onto the battlefield, then shuffle."
/// (CR 110.4a, 202.3, 107.3a, 701.23b): the search of a hidden zone for a stated quality may find nothing, and the library
/// is shuffled either way.
fn wargate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::cards(select::up_to(1)).with(select::PERMANENT_CARD).with(select::mana_value_at_most(item.x)).called("permanent");
    library::find_to_battlefield(g, item.controller, item.object, rule, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], wargate), ..oracle::WARGATE };
