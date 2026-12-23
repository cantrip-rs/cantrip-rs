use cantrip_api::*;
use cantrip_mechanics::effects::minus_one_counters_on_target;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{damage_target, targets};
use cantrip_oracle as oracle;

/// "When this creature enters, put a -1/-1 counter on target creature you control. This creature deals 3 damage to target opponent or
/// planeswalker." Two targets, each acting on its own slot (CR 608.2b, 608.2c): a gone creature gets no counter, and a gone
/// opponent or planeswalker takes no damage; the other half still happens.
fn minus_one_counter_then_three_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    minus_one_counters_on_target::<1>(g, item)?;
    damage_target(g, item, 1, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        minus_one_counter_then_three_damage,
        "When this creature enters, put a -1/-1 counter on target creature you control. This creature deals 3 damage to target opponent or planeswalker.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL, targets::OPPONENT_OR_PLANESWALKER])],
    ..oracle::MANTICORE_OF_THE_GAUNTLET
};
