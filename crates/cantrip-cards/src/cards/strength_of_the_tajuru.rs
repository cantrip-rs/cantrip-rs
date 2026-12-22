use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Put X +1/+1 counters on each of them" (CR 107.3a, 122.1, 608.2b): on every target still legal, all as one event.
fn x_counters_on_each_of_them(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = i32::try_from(item.x).unwrap_or(i32::MAX);
    let puts: Vec<_> = targets::legal_objects(g, item).into_iter().map(|creature| (creature, CounterKind::PlusOne, x)).collect();
    g.add_counters_together(&puts);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: multikicker(mana("{1}")),
    // "Choose target creature, then choose another target creature for each time this spell was kicked."
    spell: spell(&[targets::CREATURE.another_for_each_kick()], x_counters_on_each_of_them),
    ..oracle::STRENGTH_OF_THE_TAJURU
};
