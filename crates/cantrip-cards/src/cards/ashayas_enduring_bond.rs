use cantrip_api::*;
use cantrip_mechanics::discover;
use cantrip_oracle as oracle;

/// "Discover X, where X is the amount of mana spent to cast this spell." (CR 701.57a, 601.2h): the mana spent on the spell, read
/// from the spell's own object as Molten Note reads it.
fn discover_mana_spent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let spent = g.obj(item.object).spent.total();
    discover::discover(g, item.controller, spent as u32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], discover_mana_spent),
    ..oracle::ASHAYAS_ENDURING_BOND
};
