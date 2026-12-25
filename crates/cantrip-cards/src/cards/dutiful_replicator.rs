use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{copy, effects, targets};
use cantrip_oracle as oracle;

const PAY: Question = Question::new(
    "Pay",
    "pay {cost}? If you do, create a token that's a copy of target token you control not named Dutiful Replicator.",
    "",
    "Pay {cost}",
    "Don't pay",
);

/// "Target token you control not named Dutiful Replicator" (CR 115.1, 111.1): a token on the battlefield its controller
/// controls and whose name is not Dutiful Replicator.
fn token_you_control_not_named_dutiful_replicator(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::TOKEN_YOU_CONTROL.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).name != "Dutiful Replicator")
}

const TOKEN_YOU_CONTROL_NOT_NAMED_DUTIFUL_REPLICATOR: TargetSpec = target(token_you_control_not_named_dutiful_replicator);

/// "When this creature enters, you may pay {1}. When you do, create a token that's a copy of target token you control not
/// named Dutiful Replicator." (CR 603.1, 603.12, 707.2): the payment is asked as the ability resolves, and the reflexive
/// trigger makes the copy.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        |g, item| effects::may_pay_then_when_you_do(g, item, &CARD, cost("{1}"), &PAY),
        "When this creature enters, you may pay {1}. When you do, create a token that's a copy of target token you control not named Dutiful Replicator.",
    )],
    delayed: &[delayed_trigger(
        copy::create_token_copy_of_target,
        "When you do, create a token that's a copy of target token you control not named Dutiful Replicator.",
    )
    .targets(&[TOKEN_YOU_CONTROL_NOT_NAMED_DUTIFUL_REPLICATOR])],
    ..oracle::DUTIFUL_REPLICATOR
};
