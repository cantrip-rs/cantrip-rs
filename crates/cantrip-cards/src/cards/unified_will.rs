use cantrip_api::*;
use cantrip_mechanics::{creatures_you_control, targets};
use cantrip_oracle as oracle;

/// "Counter target spell if you control more creatures than that spell's controller." (CR 701.6a): both counts are taken only as this
/// resolves, and at equal ones nothing happens (the ruling).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    if creatures_you_control(g, item.controller) > creatures_you_control(g, g.controller(spell)) {
        g.counter(spell);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL], effect), ..oracle::UNIFIED_WILL };
