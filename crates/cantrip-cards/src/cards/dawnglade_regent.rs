use cantrip_api::*;
use cantrip_mechanics::{effects, statics::have_hexproof, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "As long as you're the monarch, permanents you control have hexproof" (CR 726.1, 702.11b): the affected permanent is one this
/// creature's controller controls, read while that player is the monarch; the condition is re-read in every layer pass, so it
/// stops at once when another player becomes the monarch.
fn your_permanents_while_you_are_the_monarch(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    let controller = q.controller(source);
    q.state().player(controller).monarch && q.controller(affected) == controller
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, effects::become_monarch, "When this creature enters, you become the monarch.")],
    statics: &[static_ability(
        Layer::Ability,
        your_permanents_while_you_are_the_monarch,
        have_hexproof,
        "As long as you're the monarch, permanents you control have hexproof.",
    )],
    ..oracle::DAWNGLADE_REGENT
};
