use cantrip_api::*;
use cantrip_mechanics::effects::{self, ask_may};
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_oracle as oracle;

/// "You may distribute five +1/+1 counters among any number of target creatures" (CR 603.3d, 601.2d, 608.2d): the targets and their
/// shares are fixed as the trigger goes on the stack (the `Divide`); whether to distribute is the controller's choice as it resolves.
/// Nothing is asked when no target is still legal (CR 608.2b); declining puts none.
fn may_distribute_five_plus_one_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let any_legal = (0..item.target_count as usize).any(|slot| targets::object(g, item, slot).is_some());
    if any_legal && ask_may(g, item.controller, item.object, Purpose::PutCounters(CounterKind::PlusOne, 5))? {
        return effects::distribute_plus_one_counters(g, item);
    }
    Ok(())
}

/// Jugan, the Rising Star: "When Jugan dies, you may distribute five +1/+1 counters among any number of target creatures" (CR 603.10a).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        may_distribute_five_plus_one_counters,
        "When Jugan dies, you may distribute five +1/+1 counters among any number of target creatures.",
    )
    .targets(&[targets::CREATURE.between(0, TargetSpec::ANY_NUMBER)])
    .divide(Divide { total: 5, reads: None })],
    ..oracle::JUGAN_THE_RISING_STAR
};
