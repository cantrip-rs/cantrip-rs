use cantrip_api::*;
use cantrip_mechanics::{counter_unless_pays, targets, you_control_a_creature_with_flying};
use cantrip_oracle as oracle;

/// Counter target spell unless its controller pays {1}; {4} instead if you control a creature with flying as this
/// resolves (CR 118.12, 608.2c). The spell's controller is asked, and may make mana for it while asked.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if targets::object(g, item, 0).is_none() {
        return Ok(());
    }
    let flyer = you_control_a_creature_with_flying(g, &g.item_asker(item, item.controller));
    let price = if flyer { 4 } else { 1 };
    counter_unless_pays(g, item, 0, generic(price))?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], effect),
    ..oracle::LOFTY_DENIAL
};
