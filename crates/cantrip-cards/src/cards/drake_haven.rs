use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("PayForDrake", "pay {cost} to create a 2/2 blue Drake creature token with flying?", "", "Pay {cost}", "Don't pay");

/// "You may pay {1}. If you do, create a 2/2 blue Drake creature token with flying." (CR 118.12, 111.1): the payment is asked as the
/// ability resolves, and the token is made only if it is paid.
fn pay_one_for_a_drake(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}"), &PAY)? {
        tokens::create(g, item.controller, &tokens::DRAKE, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "Whenever you cycle or discard a card" triggers once when a card is cycled (CR 702.29d), and cycling always discards the card
    // (CR 702.29a): the discard is the one event to listen to.
    abilities: &[triggered(
        triggers::YOU_DISCARD,
        pay_one_for_a_drake,
        "Whenever you cycle or discard a card, you may pay {1}. If you do, create a 2/2 blue Drake creature token with flying.",
    )],
    ..oracle::DRAKE_HAVEN
};

pub static EXTRA: &[&CardDef] = &[&tokens::DRAKE];
