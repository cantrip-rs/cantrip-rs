use cantrip_api::*;
use cantrip_mechanics::{attach, targets};
use cantrip_oracle as oracle;

/// "Exile target attacking creature and all Equipment attached to it." (CR 608.2c, 301.5c): the Equipment is found while the
/// creature is still on the battlefield, since exiling it unattaches them. Each piece is exiled whoever controls it.
fn exile_it_and_its_equipment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let mut exiled = attach::equipment_attached_to(g, creature);
    exiled.push(creature);
    g.exile_all(&exiled);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ATTACKING_CREATURE], exile_it_and_its_equipment),
    ..oracle::SOUL_NOVA
};
