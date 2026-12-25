use cantrip_api::*;
use cantrip_mechanics::{epic, library, select};
use cantrip_oracle as oracle;

/// "Search your library for an enchantment card, put it onto the battlefield, then shuffle." (CR 701.23a, 701.23b.) Then epic (CR
/// 702.50a).
fn find_an_enchantment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_battlefield(g, item.controller, item.object, select::ENCHANTMENT_CARD, false)?;
    epic::epic(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], find_an_enchantment), delayed: &[epic::TRIGGER], ..oracle::ENDURING_IDEAL };
