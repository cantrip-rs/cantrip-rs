use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

static MAY_RETURN_LANDS: Question = Question::new("ReturnToHand", "return the target land cards to your hand?", "", "Return them", "Leave them");

/// "When this creature enters, you may return up to two target land cards from your graveyard to your hand" (CR 603.2, 608.2b): the
/// targets are chosen as the trigger goes on the stack; as it resolves the player is asked once, and if they say yes the legal ones
/// return together. Nothing is asked when none of the targets is still legal.
fn may_return_up_to_two_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lands = targets::legal_objects(g, item);
    if !lands.is_empty() && effects::ask_may(g, item.controller, item.object, Purpose::Ask(&MAY_RETURN_LANDS))? {
        g.return_to_hand(&lands);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        may_return_up_to_two_lands,
        "When this creature enters, you may return up to two target land cards from your graveyard to your hand.",
    )
    .targets(&[targets::LAND_CARD_IN_YOUR_GRAVEYARD.between(0, 2)])],
    ..oracle::TILLING_TREEFOLK
};
