use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets, triggers};
use cantrip_oracle as oracle;

const PUT_ON_BOTTOM: Question =
    Question::new("PutOnBottom", "put the target card on the bottom of its owner's library?", "", "Put it on the bottom", "Leave it");

/// "You may put target card from a graveyard on the bottom of its owner's library" (CR 400.3, 608.2d): asked on resolution,
/// which does not come once the target is no longer legal (CR 608.2b).
fn may_put_first_target_on_the_bottom(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&PUT_ON_BOTTOM))? {
        return library::put_first_target_on_the_bottom(g, item);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        may_put_first_target_on_the_bottom,
        "When this creature enters, you may put target card from a graveyard on the bottom of its owner's library.",
    )
    .targets(&[targets::CARD_IN_A_GRAVEYARD])],
    ..oracle::NANTUKO_TRACER
};
