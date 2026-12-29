use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Search your library for X cards, then shuffle and put those cards on top in any order." (CR 701.23b, 701.24b, 401.4):
/// any cards, so X must be found, or as many as there are.
fn dream(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::cards(select::as_many_as_can(u32::from(item.x)));
    library::find_to_top(g, item.controller, item.object, rule, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], dream),
    // "As an additional cost to cast this spell, discard X cards." (CR 601.2b, 118.8, 107.3a)
    additional_cost: Some(discard_x_cards()),
    ..oracle::INSIDIOUS_DREAMS
};
