use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{1}{U}: Put a hatchling counter on this creature. Then if there are five or more hatchling counters on it, remove all of them and
/// transform it." (CR 608.2c, 122.1, 701.27a): the counter goes on as the ability resolves; at five or more, all of them come off and it
/// transforms. The counters are taken off as the ability resolves, not as a cost (CR 608.2c).
fn put_hatchling_then_transform_at_five(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::Hatchling, 1);
    g.end_sentence();
    let counters = g.obj(item.object).counters(CounterKind::Hatchling);
    if counters >= 5 {
        g.remove_counters(item.object, CounterKind::Hatchling, counters);
        effects::transform_self(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{U}"),
        put_hatchling_then_transform_at_five,
        "{1}{U}: Put a hatchling counter on this creature. Then if there are five or more hatchling counters on it, remove all of them and transform it.",
    )],
    ..oracle::LUDEVICS_TEST_SUBJECT
};
