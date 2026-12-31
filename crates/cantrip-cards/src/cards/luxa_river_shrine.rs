use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{1}, {T}: You gain 1 life. Put a brick counter on this artifact." (CR 602.2, 122.1): the cost is paid first, then the life gain
/// and the counter both happen as the ability resolves, the counter going on the artifact that is the source of the ability.
fn gain_one_life_and_put_a_brick_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::gain_life(g, item, 1)?;
    g.end_sentence();
    g.add_counters(item.object, CounterKind::Brick, 1);
    Ok(())
}

/// "Activate only if there are three or more brick counters on this artifact" (CR 602.5b): counted on the artifact that is the
/// source of the ability, whenever the activation is asked for (a restriction on activating, not a condition on resolving).
fn three_or_more_brick_counters(q: &dyn Query, asker: &Asker) -> bool {
    q.state().obj(asker.source).counters(CounterKind::Brick) >= 3
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}").and(TAP),
            gain_one_life_and_put_a_brick_counter,
            "{1}, {T}: You gain 1 life. Put a brick counter on this artifact.",
        ),
        ability(
            TAP,
            effects::gain_life_amount::<2>,
            "{T}: You gain 2 life. Activate only if there are three or more brick counters on this artifact.",
        )
        .condition(three_or_more_brick_counters),
    ],
    ..oracle::LUXA_RIVER_SHRINE
};
