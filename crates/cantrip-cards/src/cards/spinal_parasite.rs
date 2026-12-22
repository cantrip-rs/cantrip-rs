use cantrip_api::*;
use cantrip_mechanics::{sunburst, targets};
use cantrip_oracle as oracle;

/// "Remove a counter from target permanent." (CR 122.1, 608.2d): the kind is chosen as it resolves, among the kinds on that
/// permanent; a permanent with no counters, or an illegal target, has nothing removed.
fn remove_a_counter_from_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let Some(kind) = g.choose_counter_kind(item.controller, item.object, permanent)? else { return Ok(()) };
    g.remove_counters(permanent, kind, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(sunburst::enters),
    abilities: &[ability(
        remove_counters(CounterKind::PlusOne, 2),
        remove_a_counter_from_target,
        "Remove two +1/+1 counters from this creature: Remove a counter from target permanent.",
    )
    .targets(&[targets::PERMANENT])],
    ..oracle::SPINAL_PARASITE
};
