use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Remove a -1/-1 counter from target creature. If you do, you gain 2 life" (CR 122.1, 119.3, 608.2b): the life is gained only if a
/// counter was really removed.
fn remove_minus_one_counter_from_target_creature_and_gain_two_if_you_do(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    if g.remove_counters(creature, CounterKind::MinusOne, 1) > 0 {
        g.gain_life(item.controller, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{W}, {T}"),
        remove_minus_one_counter_from_target_creature_and_gain_two_if_you_do,
        "{W}, {T}: Remove a -1/-1 counter from target creature. If you do, you gain 2 life.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::WOELEECHER
};
