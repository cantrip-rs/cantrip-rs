use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "You may return another permanent you control to its owner's hand" (CR 603.6a, 608.2d).
fn may_return_another_permanent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_return_one_you_control_to_hand(g, item, |_, id| id != item.object).map(|_| ())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, may_return_another_permanent, "When this creature enters, you may return another permanent you control to its owner's hand."),
    ],
    ..oracle::AVIARY_MECHANIC
};
