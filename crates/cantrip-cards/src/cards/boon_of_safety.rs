use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Put a shield counter on target creature. Scry 1." (CR 122.1c, 701.22a): what the counter does is the core's.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::put_counters_on_target::<{ CounterKind::Shield as usize }, 1>(g, item)?;
    effects::scry_one(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::BOON_OF_SAFETY };
