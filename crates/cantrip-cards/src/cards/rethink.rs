use cantrip_api::*;
use cantrip_mechanics::{counter_unless_pays_x, targets};
use cantrip_oracle as oracle;

/// "Counter target spell unless its controller pays {X}, where X is its mana value." (CR 118.12a, 107.3c, 202.3): the mana value it has on
/// the stack as this resolves.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    let mana_value = g.mana_value(spell);
    counter_unless_pays_x(g, item, 0, mana_value)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL], effect), ..oracle::RETHINK };
