use cantrip_api::*;
use cantrip_mechanics::{history, targets};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on target creature. Morbid — Put three +1/+1 counters on that creature instead if a creature died this
/// turn." (CR 122.1, 700.4): the count is judged as the spell resolves; the counters go on the target, not on the spell.
fn hunger(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let counters = if history::creatures_died_this_turn(g, None) > 0 { 3 } else { 1 };
    g.add_counters(creature, CounterKind::PlusOne, counters);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], hunger),
    ..oracle::HUNGER_OF_THE_HOWLPACK
};
