use cantrip_api::*;
use cantrip_mechanics::{copy, destroy_target, targets};
use cantrip_oracle as oracle;

/// "Destroy target noncreature permanent. Then that permanent's controller may copy this spell and may choose a new target for that
/// copy" (CR 701.8, 707.10, 707.10c). The controller is read before the permanent is destroyed (CR 608.2h), so it still is the one
/// offered the copy. A target that has become illegal makes the whole spell fizzle (CR 608.2b), so nobody is offered the copy.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(permanent);
    destroy_target(g, item, 0);
    copy::may_copy_this_spell(g, item, controller)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONCREATURE_PERMANENT], effect),
    ..oracle::CHAIN_OF_ACID
};
