use cantrip_api::*;
use cantrip_mechanics::{backup, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Backup 1 (CR 702.165a)": the +1/+1 counter, and for another creature this creature's printed attack trigger below it, until
/// end of turn.
fn backup(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    backup::resolve(g, item, 1, &[], Some(0))
}

/// "Whenever this creature attacks, tap target artifact or creature an opponent controls" (CR 508.1, 603.2, 115.1): printed on
/// the card and granted to another creature by backup as its delayed ability (CR 702.165a).
const ATTACK: AbilityDef = triggered(triggers::THIS_ATTACKS, effects::tap_targets, "Whenever this creature attacks, tap target artifact or creature an opponent controls.")
    .targets(&[targets::ARTIFACT_OR_CREATURE_AN_OPPONENT_CONTROLS]);

pub static CARD: CardDef = CardDef {
    abilities: &[backup::trigger("When this creature enters, put a +1/+1 counter on target creature. If that's another creature, it gains the following ability until end of turn.", backup), ATTACK],
    delayed: &[ATTACK],
    ..oracle::BOLA_SLINGER
};
