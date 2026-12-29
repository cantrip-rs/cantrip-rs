use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on target creature. Put a +1/+1 counter on target creature." (CR 122.1a, 601.2c): two target slots, each
/// its own counter. The same creature may be chosen for both (the rule for each instance of "target", CR 601.2c), and each
/// target still legal as the spell resolves gets its counter (CR 608.2b).
fn counter_each_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    for slot in 0..2 {
        if let Some(creature) = targets::object(g, item, slot) {
            g.add_counters(creature, CounterKind::PlusOne, 1);
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE, targets::CREATURE], counter_each_target),
    ..oracle::COMMON_BOND
};
