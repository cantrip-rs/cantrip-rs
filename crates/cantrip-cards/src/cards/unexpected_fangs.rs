use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter and a lifelink counter on target creature." (CR 122.1a, 122.1b): one instruction, so both counters are put
/// on it at the same time.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters_together(&[(creature, CounterKind::PlusOne, 1), (creature, CounterKind::Lifelink, 1)]);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::UNEXPECTED_FANGS };
