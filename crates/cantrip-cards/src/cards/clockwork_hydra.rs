use cantrip_api::*;
use cantrip_mechanics::{damage_target, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Remove a +1/+1 counter from it. If you do, it deals 1 damage to any target" (CR 122.1, 608.2c): with no counter to remove, nothing is
/// dealt. The target was chosen as the trigger went on the stack.
fn remove_then_ping(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.remove_counters(item.object, CounterKind::PlusOne, 1) > 0 {
        damage_target(g, item, 0, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_plus_one_counters::<4>),
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS_OR_BLOCKS,
            remove_then_ping,
            "Whenever this creature attacks or blocks, remove a +1/+1 counter from it. If you do, it deals 1 damage to any target.",
        )
        .targets(&[targets::ANY]),
        ability(cost("{T}"), effects::plus_one_counter_on_this, "{T}: Put a +1/+1 counter on this creature."),
    ],
    ..oracle::CLOCKWORK_HYDRA
};
