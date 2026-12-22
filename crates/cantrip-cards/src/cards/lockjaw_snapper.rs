use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Put a -1/-1 counter on each creature with a -1/-1 counter on it" (CR 122.1, 608.2c): every creature that has one as this
/// resolves, whoever controls it, one more each and all at once.
fn a_counter_on_each_creature_with_one(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.chars(id).is(CardType::Creature) && g.obj(id).counters(CounterKind::MinusOne) > 0)
        .collect();
    effects::counters_on_each(g, &creatures, CounterKind::MinusOne, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        a_counter_on_each_creature_with_one,
        "When this creature dies, put a -1/-1 counter on each creature with a -1/-1 counter on it.",
    )],
    ..oracle::LOCKJAW_SNAPPER
};
