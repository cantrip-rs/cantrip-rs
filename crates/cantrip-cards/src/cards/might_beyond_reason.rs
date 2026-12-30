use cantrip_api::*;
use cantrip_mechanics::{delirium, effects, targets};
use cantrip_oracle as oracle;

/// "Put two +1/+1 counters on target creature", or three with delirium (CR 207.2c): the graveyard is read as the spell
/// resolves, so the count is the one the graveyard gives then, on the creature that is still a legal target.
fn counters_on_target_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if delirium(g, item.controller) {
        effects::put_counters_on_target::<{ CounterKind::PlusOne as usize }, 3>(g, item)
    } else {
        effects::put_counters_on_target::<{ CounterKind::PlusOne as usize }, 2>(g, item)
    }
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], counters_on_target_creature),
    ..oracle::MIGHT_BEYOND_REASON
};
