use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "You may return a land you control to its owner's hand" (CR 608.2d): the land is chosen as the ability resolves, or none.
fn may_return_a_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_return_one_you_control_to_hand(g, item, |q, id| q.chars(id).is(CardType::Land)).map(|_| ())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        may_return_a_land,
        "When this creature enters, you may return a land you control to its owner's hand.",
    )],
    ..oracle::TAZEEM_RAPTOR
};
