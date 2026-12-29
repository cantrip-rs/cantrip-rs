use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Counter target spell if its controller is poisoned." (CR 122.1f): the controller's poison counters are read as this resolves
/// (CR 608.2h); a controller with none has the spell resolve as it would have.
fn counter_if_its_controller_is_poisoned(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    if g.state().player(g.controller(spell)).poison() >= 1 {
        g.counter(spell);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL], counter_if_its_controller_is_poisoned), ..oracle::CORRUPTED_RESOLVE };
