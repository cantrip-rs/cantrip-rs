use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

const PAY_TO_PROLIFERATE: Question = Question::new("Pay", "pay {cost} to proliferate?", "", "Pay {cost}", "Don't pay");

/// "When Venomous Brutalizer enters, you may pay {1}{G}. If you do, proliferate." (CR 118.12, 608.2d, 701.34a): the payment is
/// chosen as the ability resolves; proliferate follows only if it was made.
fn pay_to_proliferate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}{G}"), &PAY_TO_PROLIFERATE)? {
        effects::proliferate(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        pay_to_proliferate,
        "When Venomous Brutalizer enters, you may pay {1}{G}. If you do, proliferate.",
    )],
    ..oracle::VENOMOUS_BRUTALIZER
};
