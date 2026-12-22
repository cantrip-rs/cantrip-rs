use cantrip_api::*;
use cantrip_mechanics::combat;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "This creature can block an additional creature each combat as long as you're the monarch." A static ability whose
/// condition is read whenever blocks are counted (CR 509.1b): the additional capacity exists only while the creature's
/// controller is the monarch, so it is lost the moment another player becomes the monarch.
fn additional_while_monarch(q: &dyn Query, source: ObjectId, blocker: ObjectId) -> Option<BlockCapacity> {
    if q.state().player(q.controller(source)).monarch {
        combat::can_block_an_additional_creature(q, source, blocker)
    } else {
        None
    }
}

/// "When this creature enters, you become the monarch." (CR 726.1)
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, effects::become_monarch, "When this creature enters, you become the monarch.")],
    block_capacities: &[additional_while_monarch],
    ..oracle::ENTOURAGE_OF_TREST
};
