use cantrip_api::*;
use cantrip_mechanics::{effects, select, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, you may sacrifice another creature. If you do, put two +1/+1 counters on this creature, then scry
/// 2." (CR 603.1, 608.2c-d): the sacrifice is chosen as the ability resolves and may be declined; the counters and the scry come
/// only if a creature was actually sacrificed. The counters go on this creature while it is on the battlefield.
fn may_sacrifice_for_counters_then_scry(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::may_sacrifice(g, item.controller, item.object, select::another_creature_permanents(select::up_to(1)))?.is_empty() {
        effects::two_plus_one_counters_on_this(g, item)?;
        effects::scry_two(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        may_sacrifice_for_counters_then_scry,
        "When this creature enters, you may sacrifice another creature. If you do, put two +1/+1 counters on this creature, then scry 2.",
    )],
    ..oracle::UNDERCITY_SCAVENGER
};
