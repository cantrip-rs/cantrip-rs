use cantrip_api::*;
use cantrip_mechanics::{effects, modified, targets, triggers};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on target creature you control. Then this creature deals X damage to each opponent, where X is the number
/// of modified creatures you control other than this creature" (CR 608.2c, 122.1): X is counted after the counter is put, and an
/// illegal target (CR 608.2b) means nothing happens at all, which the engine does before this runs.
fn counter_then_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::plus_one_counters_on_target::<1>(g, item)?;
    let modified_others = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| id != item.object && g.chars(id).is(CardType::Creature) && modified::is_modified(g, id))
        .count();
    effects::damage_each_opponent(g, item, modified_others as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        counter_then_damage,
        "Whenever this creature attacks, put a +1/+1 counter on target creature you control. Then this creature deals X damage to each opponent, where X is the number of modified creatures you control other than this creature. (Equipment, Auras you control, and counters are modifications.)",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::THUNDERING_RAIJU
};
