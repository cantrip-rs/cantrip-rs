use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +2/+2 until end of turn. Put a flying counter on it. Scry 1." The pump, then the flying counter, then the
/// scry, each as the spell resolves (CR 611.2a, 122.1).
fn pump_flying_counter_then_scry(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets::<2, 2>(g, item)?;
    effects::put_counters_on_target::<{ CounterKind::Flying as usize }, 1>(g, item)?;
    effects::scry_one(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], pump_flying_counter_then_scry),
    ..oracle::WING_IT
};
