use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::select;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "When this creature enters, you may sacrifice a creature or land. If you do, put two +1/+1 counters on this creature" (CR 608.2c,
/// 608.2d, 701.21a, 122.1): the controller chooses as the ability resolves whether to sacrifice one creature or land they control,
/// and only if they did, the counters go on this creature.
fn may_sacrifice_a_creature_or_land_for_two_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::may_sacrifice(g, item.controller, item.object, select::CREATURE_OR_LAND_CARD)?.is_empty() {
        effects::two_plus_one_counters_on_this(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        may_sacrifice_a_creature_or_land_for_two_counters,
        "When this creature enters, you may sacrifice a creature or land. If you do, put two +1/+1 counters on this creature.",
    )],
    ..oracle::HARVESTER_TROLL
};
