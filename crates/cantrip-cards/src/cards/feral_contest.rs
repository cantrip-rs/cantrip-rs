use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on target creature you control. Another target creature blocks it this turn if able." (CR 122.1, 509.1c,
/// 608.2c). Each target is judged alone (CR 608.2b): with only the first illegal the second must still block it if able, and with
/// only the second illegal the first still gets the counter (the rulings of 2010-03-01).
fn counter_and_must_be_blocked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = targets::object(g, item, 0) {
        g.add_counters(creature, CounterKind::PlusOne, 1);
    }
    g.end_sentence();
    if let (Target::Object(attacker), Some(blocker)) = (item.target(0), targets::object(g, item, 1)) {
        g.add_effect(item.object, blocker, EffectKind::MustBlockAttacker(attacker), Duration::EndOfTurn);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_OTHER_THAN_THOSE_CHOSEN], counter_and_must_be_blocked),
    ..oracle::FERAL_CONTEST
};
