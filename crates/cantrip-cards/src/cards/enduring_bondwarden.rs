use cantrip_api::*;
use cantrip_mechanics::effects::put_its_counters_on_target;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_mechanics::{backup, targets};
use cantrip_oracle as oracle;

/// "Backup 1 (CR 702.165a)": the +1/+1 counter, and for another creature this creature's printed dies trigger below it, until
/// end of turn.
fn backup(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    backup::resolve(g, item, 1, &[], Some(0))
}

/// "When this creature dies, put its counters on target creature you control" (CR 700.4, 603.10a): the counters it had as it
/// last existed go onto the target. Printed on the card and granted to another creature by backup as its delayed ability.
const DIES: AbilityDef = triggered(THIS_DIES, put_its_counters_on_target, "When this creature dies, put its counters on target creature you control.")
    .targets(&[targets::CREATURE_YOU_CONTROL]);

pub static CARD: CardDef = CardDef {
    abilities: &[backup::trigger("When this creature enters, put a +1/+1 counter on target creature. If that's another creature, it gains the following ability until end of turn.", backup), DIES],
    delayed: &[DIES],
    ..oracle::ENDURING_BONDWARDEN
};
