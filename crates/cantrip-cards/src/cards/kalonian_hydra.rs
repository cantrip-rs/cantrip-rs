use cantrip_api::*;
use cantrip_mechanics::{double, effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, double the number of +1/+1 counters on each creature you control" (CR 701.10e).
fn double_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    double::counters_on_creatures_you_control(g, item.controller, CounterKind::PlusOne);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        double_counters,
        "Whenever this creature attacks, double the number of +1/+1 counters on each creature you control.",
    )],
    enters: Some(effects::enters_with_plus_one_counters::<4>),
    ..oracle::KALONIAN_HYDRA
};
