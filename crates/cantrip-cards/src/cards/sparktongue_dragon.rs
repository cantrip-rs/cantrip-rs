use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Pay", "pay {cost} to have it deal 3 damage to any target?", "", "Pay {cost}", "Don't pay");

/// "When this creature enters, you may pay {2}{R}. When you do, it deals 3 damage to any target" (CR 603.12): the payment is
/// asked as the trigger resolves, and the reflexive trigger chooses its target when it is put on the stack, if the payment
/// is made. Flying is the core's, read from the card's JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        |g, item| effects::may_pay_then_when_you_do(g, item, &CARD, cost("{2}{R}"), &PAY),
        "When this creature enters, you may pay {2}{R}. When you do, it deals 3 damage to any target.",
    )],
    delayed: &[delayed_trigger(effects::damage_first_target::<3>, "When you do, it deals 3 damage to any target.").targets(&[targets::ANY])],
    ..oracle::SPARKTONGUE_DRAGON
};
