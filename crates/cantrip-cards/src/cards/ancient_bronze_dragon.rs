use cantrip_api::*;
use cantrip_mechanics::{effects, roll_table, targets, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER};
use cantrip_oracle as oracle;

/// "Put X +1/+1 counters on each of up to two target creatures, where X is the result" (CR 122.1): X is the roll, and
/// each target still legal as this resolves gets them, all in one event (CR 608.2b).
fn counters_on_each_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    effects::counters_on_each(g, &creatures, CounterKind::PlusOne, item.x as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER,
        roll_table::roll_d20_then_when_you_do::<true>,
        "Whenever this creature deals combat damage to a player, roll a d20. When you do, put X +1/+1 counters on each of up to two target creatures, where X is the result.",
    )],
    delayed: &[delayed_trigger(
        counters_on_each_target,
        "When you do, put X +1/+1 counters on each of up to two target creatures, where X is the result.",
    )
    .targets(&[TargetSpec { min: 0, max: 2, ..targets::CREATURE }])],
    ..oracle::ANCIENT_BRONZE_DRAGON
};
