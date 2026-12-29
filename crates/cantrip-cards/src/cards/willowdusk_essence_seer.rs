use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Put a number of +1/+1 counters on it equal to the amount of life you gained this turn or the amount of life you lost this
/// turn, whichever is greater." (CR 119.3, 608.2h): both totals read as the ability resolves; nothing for two zeros.
fn counters_for_life_gained_or_lost(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let history = g.history();
    let x = history.life_gained(item.controller).max(history.life_lost(item.controller));
    g.add_counters(creature, CounterKind::PlusOne, x as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}").and(TAP),
        counters_for_life_gained_or_lost,
        "{1}, {T}: Choose another target creature. Put a number of +1/+1 counters on it equal to the amount of life you gained this turn or the amount of life you lost this turn, whichever is greater. Activate only as a sorcery.",
    )
    .targets(&[targets::OTHER_CREATURE])
    .sorcery_speed()],
    ..oracle::WILLOWDUSK_ESSENCE_SEER
};
