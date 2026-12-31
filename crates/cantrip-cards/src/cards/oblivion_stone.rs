use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy each nonland permanent without a fate counter on it, then remove all fate counters from all permanents."
/// (CR 701.8a, 608.2c, 122.1): everything without one is destroyed at once, the Stone itself already gone as the cost; then
/// every fate counter comes off every permanent left, one on a land or an indestructible survivor too.
fn destroy_the_unfated(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| !g.chars(id).is(CardType::Land) && g.obj(id).counters(CounterKind::Fate) == 0)
        .collect();
    g.destroy_all(&doomed);
    g.end_sentence();
    let permanents: Vec<ObjectId> = g.state().battlefield().to_vec();
    instruction(g, |g| {
        for id in permanents {
            let fate = g.obj(id).counters(CounterKind::Fate);
            g.remove_counters(id, CounterKind::Fate, fate);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{4}, {T}"),
            effects::put_counters_on_target::<{ CounterKind::Fate as usize }, 1>,
            "{4}, {T}: Put a fate counter on target permanent.",
        )
        .targets(&[targets::PERMANENT]),
        ability(
            cost("{5}, {T}").and(SACRIFICE_THIS),
            destroy_the_unfated,
            "{5}, {T}, Sacrifice this artifact: Destroy each nonland permanent without a fate counter on it, then remove all fate counters from all permanents.",
        ),
    ],
    ..oracle::OBLIVION_STONE
};
