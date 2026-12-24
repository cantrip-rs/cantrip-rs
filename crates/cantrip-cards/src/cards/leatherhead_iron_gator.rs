use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// "Whenever Leatherhead attacks, put two +1/+1 counters on each creature you control." (CR 122.1, 608.2): the creatures its
/// controller controls as it resolves, all at once, Leatherhead among them; another player's creatures get none.
fn two_counters_on_each_creature_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counters_on_creatures_you_control(g, item.controller, CounterKind::PlusOne, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        two_counters_on_each_creature_you_control,
        "Whenever Leatherhead attacks, put two +1/+1 counters on each creature you control.",
    )],
    ..oracle::LEATHERHEAD_IRON_GATOR
};
