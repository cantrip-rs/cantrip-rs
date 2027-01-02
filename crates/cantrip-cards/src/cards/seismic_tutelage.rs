use cantrip_api::*;
use cantrip_mechanics::{attach, double, targets, triggers};
use cantrip_oracle as oracle;

/// "Double the number of +1/+1 counters on it." (CR 701.10e): "it" is the creature that attacked, the trigger's subject.
fn double_the_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = item.subject.object() {
        double::counters(g, &[creature], CounterKind::PlusOne);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[
        triggered(triggers::THIS_ENTERS, attach::plus_one_counter_on_enchanted_creature, "When this Aura enters, put a +1/+1 counter on enchanted creature."),
        triggered(triggers::ATTACHED_CREATURE_ATTACKS_SUBJECT, double_the_counters, "Whenever enchanted creature attacks, double the number of +1/+1 counters on it."),
    ],
    ..oracle::SEISMIC_TUTELAGE
};
