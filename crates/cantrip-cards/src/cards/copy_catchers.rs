use cantrip_api::*;
use cantrip_mechanics::{copy, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("PayToCopy", "pay {cost} to create a token that's a copy of {subject}?", "", "Pay {cost}", "Don't pay");

/// "You may pay {1}{U}. If you do, create a token that's a copy of this creature" (CR 118.12, 707.2, 608.2h).
fn pay_for_a_copy_of_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}{U}"), &PAY)? {
        copy::create_token_copy_of_it(g, item, |_, values| values)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_SURVEIL,
        pay_for_a_copy_of_it,
        "Whenever you surveil, you may pay {1}{U}. If you do, create a token that's a copy of this creature.",
    )],
    ..oracle::COPY_CATCHERS
};
