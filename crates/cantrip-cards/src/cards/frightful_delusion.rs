use cantrip_api::*;
use cantrip_mechanics::{counter_unless_pays, discard_chosen, targets};
use cantrip_oracle as oracle;

/// "Counter target spell unless its controller pays {1}. That player discards a card." (CR 118.12a, 701.9): the controller is read while
/// the spell is still on the stack (CR 608.2h), and discards whether or not {1} was paid (the ruling); with its one target gone the
/// spell doesn't resolve, and nobody discards (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    let that_player = g.controller(spell);
    counter_unless_pays(g, item, 0, generic(1))?;
    g.end_sentence();
    discard_chosen(g, that_player, item.object, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL], effect), ..oracle::FRIGHTFUL_DELUSION };
