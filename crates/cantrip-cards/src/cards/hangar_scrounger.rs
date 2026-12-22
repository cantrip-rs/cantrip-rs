use cantrip_api::*;
use cantrip_mechanics::{backup, effects, triggers};
use cantrip_oracle as oracle;

/// "Backup 1 (CR 702.165a)": the +1/+1 counter, and for another creature this creature's printed ability below it, the tap
/// trigger (CR 603.2), until end of turn.
fn backup(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    backup::resolve(g, item, 1, &[], Some(0))
}

const TAPPED: AbilityDef = triggered(
    triggers::THIS_BECOMES_TAPPED,
    |g, item| effects::may_discard_to_draw(g, item, 1),
    "Whenever this creature becomes tapped, you may discard a card. If you do, draw a card.",
);

pub static CARD: CardDef = CardDef {
    abilities: &[backup::trigger("When this creature enters, put a +1/+1 counter on target creature. If that's another creature, it gains the following ability until end of turn.", backup), TAPPED],
    delayed: &[TAPPED],
    ..oracle::HANGAR_SCROUNGER
};
