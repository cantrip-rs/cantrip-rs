use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "You get an amount of {E} equal to this creature's power. Then you may pay one or more {E}. If you do, put that many +1/+1 counters
/// on this creature." (CR 107.14, 608.2h, 122.1a): its power as this resolves, or as it last was on the battlefield, and none for a
/// power below 0 (CR 107.1b); everything its controller has may be paid, what was just gotten included.
fn energy_for_power_then_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let power = targets::power_or_last_known(&*g, item.object).max(0);
    g.change_energy(item.controller, power);
    g.end_sentence();
    let paid = effects::pay_any_energy(g, item)?;
    g.add_counters(item.object, CounterKind::PlusOne, paid as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::ward::<2>("Ward {2}"),
        triggered(
            triggers::YOUR_UPKEEP,
            energy_for_power_then_counters,
            "At the beginning of your upkeep, you get an amount of {E} (energy counters) equal to this creature's power. Then you may pay one or more {E}. If you do, put that many +1/+1 counters on this creature.",
        ),
    ],
    ..oracle::RAMPAGING_AETHERHOOD
};
