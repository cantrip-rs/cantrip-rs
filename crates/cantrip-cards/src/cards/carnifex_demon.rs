use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Put a -1/-1 counter on each other creature." (CR 122.1a, 608.2h): every creature but this one, whoever controls it, all at
/// once. A Demon that left and came back is a new object, so it is another creature (CR 400.7).
fn a_counter_on_each_other_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut creatures = effects::creatures_on_the_battlefield(g);
    creatures.retain(|&id| id != item.object);
    effects::counters_on_each(g, &creatures, CounterKind::MinusOne, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_minus_one_counters::<2>),
    abilities: &[ability(
        cost("{B}").and(remove_counters(CounterKind::MinusOne, 1)),
        a_counter_on_each_other_creature,
        "{B}, Remove a -1/-1 counter from this creature: Put a -1/-1 counter on each other creature.",
    )],
    ..oracle::CARNIFEX_DEMON
};
