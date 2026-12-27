use cantrip_api::*;
use cantrip_mechanics::{effects, library, select};
use cantrip_oracle as oracle;

/// "You may sacrifice a planeswalker. If you do, search your library for a planeswalker card, put it onto the battlefield,
/// then shuffle." The sacrifice is chosen as the spell resolves (CR 608.2d) and may be declined; the search follows only a
/// sacrifice that happened (CR 608.2c).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::may_sacrifice(g, item.controller, item.object, select::PLANESWALKER_CARD)?.is_empty() {
        library::find_to_battlefield(g, item.controller, item.object, select::PLANESWALKER_CARD, false)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::ENTRUST_THE_SPARK };
