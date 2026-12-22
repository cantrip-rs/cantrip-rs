use cantrip_api::*;
use cantrip_mechanics::{persist, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// "Remove a -1/-1 counter from each creature you control" (CR 122.1, 608.2c): one from each creature that has any as this
/// resolves, Heartmender included.
fn remove_a_counter_from_each_creature_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    instruction(g, |g| {
        for &id in &creatures {
            g.remove_counters(id, CounterKind::MinusOne, 1);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            YOUR_UPKEEP,
            remove_a_counter_from_each_creature_you_control,
            "At the beginning of your upkeep, remove a -1/-1 counter from each creature you control.",
        ),
        persist::trigger(
            "Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)",
        ),
    ],
    ..oracle::HEARTMENDER
};
