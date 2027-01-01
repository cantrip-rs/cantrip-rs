use cantrip_api::*;
use cantrip_mechanics::{fight, targets};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on target creature you control if it's legendary. Then it fights target creature an opponent controls."
/// (CR 205.4a, 608.2b-c, 701.14): legendary or not is judged as this resolves, each target on its own. With the first illegal
/// nothing is put on and nothing fights; with only the second illegal the counter is still put on. The counter comes first.
fn counter_if_legendary_then_fight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = targets::object(g, item, 0)
        && g.chars(creature).supertypes.legendary
    {
        g.add_counters(creature, CounterKind::PlusOne, 1);
    }
    g.end_sentence();
    fight::targets_fight(g, item, 0, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_AN_OPPONENT_CONTROLS], counter_if_legendary_then_fight),
    ..oracle::ANCIENT_ANIMUS
};
