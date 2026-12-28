use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Counter target spell. Its controller loses 3 life." (CR 701.6a, 608.2c): its controller is the one it had on the stack
/// (CR 608.2h), and loses the life even when the spell can't be countered; if the target is no longer legal, nothing happens
/// (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(spell);
    g.counter(spell);
    g.end_sentence();
    g.lose_life(controller, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL], effect), ..oracle::UNDERMINE };
