use cantrip_api::*;
use cantrip_mechanics::{attach, double, targets, triggers};
use cantrip_oracle as oracle;

/// "Double the number of +1/+1 counters on enchanted creature" (CR 701.10e): as many more as it has are put on it (the ruling,
/// 2020-01-24).
fn double_the_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = g.obj(item.object).attached_to {
        double::counters(g, &[creature], CounterKind::PlusOne);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[
        triggered(triggers::THIS_ENTERS, attach::plus_one_counter_on_enchanted_creature, "When this Aura enters, put a +1/+1 counter on enchanted creature."),
        triggered(triggers::YOUR_UPKEEP, double_the_counters, "At the beginning of your upkeep, double the number of +1/+1 counters on enchanted creature."),
    ],
    ..oracle::HYDRAS_GROWTH
};
