use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy each nonland permanent without a fate counter on it, then remove all fate counters from all permanents" (CR 701.8a, 608.2c):
/// the counters are read as the ability resolves, everything without one is destroyed at once, and then every permanent left, the lands
/// and the ones not destroyed included, loses its fate counters.
fn destroy_the_unmarked_then_clear(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let unmarked: Vec<ObjectId> =
        g.state().battlefield().iter().copied().filter(|&id| !g.chars(id).is(CardType::Land) && g.obj(id).counters(CounterKind::Fate) <= 0).collect();
    g.destroy_all(&unmarked);
    g.end_sentence();
    for permanent in g.state().battlefield().to_vec() {
        let counters = g.obj(permanent).counters(CounterKind::Fate);
        g.remove_counters(permanent, CounterKind::Fate, counters);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{4}, {T}"), effects::put_counters_on_target::<{ CounterKind::Fate as usize }, 1>, "{4}, {T}: Put a fate counter on target permanent.").targets(&[targets::PERMANENT]),
        ability(cost("{5}, {T}").and(SACRIFICE_THIS), destroy_the_unmarked_then_clear, "{5}, {T}, Sacrifice this artifact: Destroy each nonland permanent without a fate counter on it, then remove all fate counters from all permanents."),
    ],
    ..oracle::OBLIVION_STONE
};
