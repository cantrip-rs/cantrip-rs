use cantrip_api::*;
use cantrip_mechanics::triggers::ARTIFACT_YOU_CONTROL_ENTERS;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("Tap", "tap it?", "", "Tap", "Do nothing");

/// "Whenever an artifact you control enters, you may tap target permanent." The target is chosen as the trigger goes on the stack;
/// as it resolves its controller chooses whether to tap it (CR 608.2d, 701.26a), with no
/// question if it is already tapped, and nothing happens if it is gone (CR 608.2b).
fn may_tap_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    if !g.obj(permanent).tapped && effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        g.tap(permanent);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(ARTIFACT_YOU_CONTROL_ENTERS, may_tap_target, "Whenever an artifact you control enters, you may tap target permanent.")
        .targets(&[targets::PERMANENT])],
    ..oracle::LUMENGRID_SENTINEL
};
