use cantrip_api::*;
use cantrip_mechanics::{coven, fight, targets};
use cantrip_oracle as oracle;

/// Coven. "If you control three or more creatures with different powers, put a +1/+1 counter on the chosen creature you
/// control. Then the chosen creatures fight each other." (CR 608.2b, 608.2h, 701.14): the condition is checked once, as the
/// spell resolves, and the counter goes on even when the other target is gone (the ruling); the fight needs both.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if coven::you_control(g, item.controller)
        && let Some(mine) = targets::object(g, item, 0)
    {
        g.add_counters(mine, CounterKind::PlusOne, 1);
    }
    g.end_sentence();
    fight::targets_fight(g, item, 0, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_YOU_DONT_CONTROL], effect),
    ..oracle::DUEL_FOR_DOMINANCE
};
