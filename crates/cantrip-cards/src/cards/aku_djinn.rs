use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on each creature each opponent controls" (CR 122.1): every creature of every opponent, all of them at once
/// (CR 608.2).
fn plus_one_counter_on_each_creature_opponents_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.chars(id).is(CardType::Creature) && g.controller(id) != item.controller)
        .collect();
    effects::counters_on_each(g, &creatures, CounterKind::PlusOne, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        plus_one_counter_on_each_creature_opponents_control,
        "At the beginning of your upkeep, put a +1/+1 counter on each creature each opponent controls.",
    )],
    ..oracle::AKU_DJINN
};
