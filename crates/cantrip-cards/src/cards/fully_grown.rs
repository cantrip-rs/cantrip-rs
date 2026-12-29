use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +3/+3 until end of turn. Put a trample counter on it." (CR 611.2a, 122.1b): the counter stays.
fn grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets::<3, 3>(g, item)?;
    g.end_sentence();
    effects::put_counters_on_target::<{ CounterKind::Trample as usize }, 1>(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], grow), ..oracle::FULLY_GROWN };
