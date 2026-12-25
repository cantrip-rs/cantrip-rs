use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{discard_chosen, targets};
use cantrip_oracle as oracle;

/// "When this creature enters, return target permanent to its owner's hand, then that player discards a card" (CR 400.3, 701.9). The
/// owner is read before the permanent leaves; nothing happens if the target is no longer legal (CR 608.2b).
fn return_target_then_its_owner_discards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let owner = g.obj(permanent).owner;
    g.return_to_hand(&[permanent]);
    discard_chosen(g, owner, item.object, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        return_target_then_its_owner_discards,
        "When this creature enters, return target permanent to its owner's hand, then that player discards a card.",
    )
    .targets(&[targets::PERMANENT])],
    ..oracle::DINROVA_HORROR
};
