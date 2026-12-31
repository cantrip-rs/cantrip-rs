use cantrip_api::*;
use cantrip_mechanics::{double, targets, triggers};
use cantrip_oracle as oracle;

/// "This creature enters with a +1/+1 counter on it for each +1/+1 counter among other creatures you control" (CR 614.1c,
/// 122.1): the counters on the creatures its controller controls, read as it enters; the creatures entering with counters
/// at the same time are not counted (ruling 2022-02-18), and this creature is not among them.
fn enters_with_a_counter_for_each_counter_on_other_creatures_you_control(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g
        .permanents_of(entering.controller)
        .into_iter()
        .filter(|&id| id != entering.object && g.chars(id).is(CardType::Creature))
        .collect();
    let total: i32 = creatures.into_iter().map(|id| g.obj(id).counters(CounterKind::PlusOne)).sum();
    entering.counters[CounterKind::PlusOne as usize] += total;
    Ok(())
}

/// "Double the number of +1/+1 counters on this creature" (CR 701.10e): only while it is still the permanent that triggered
/// (CR 400.7).
fn double_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if targets::permanent(g, item.object) {
        double::counters(g, &[item.object], CounterKind::PlusOne);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters_with_a_counter_for_each_counter_on_other_creatures_you_control),
    abilities: &[triggered(triggers::YOUR_UPKEEP, double_counters, "At the beginning of your upkeep, double the number of +1/+1 counters on this creature.")],
    ..oracle::ASCENDANT_ACOLYTE
};
