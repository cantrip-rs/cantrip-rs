use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Counter target spell. Its controller draws a card. Draw a card." (CR 701.6a, 121.1, 608.2c, 608.2h): the controller is
/// read before the spell leaves the stack, and draws even when the spell can't be countered; then you draw.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(spell);
    g.counter(spell);
    g.end_sentence();
    g.draw(controller, 1);
    g.end_sentence();
    g.draw(item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL], effect), ..oracle::DREAM_FRACTURE };
