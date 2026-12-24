use cantrip_api::*;
use cantrip_mechanics::triggers::YOU_ATTACK;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("PayToStopBlocking", "pay {cost} so target creature can't block this turn?", "", "Pay {cost}", "Don't pay");

/// "Whenever you attack, you may pay {1}{R}. When you do, target creature can't block this turn" (CR 508.1m, 118.12, 603.12): the
/// payment is made as the attack trigger resolves, and the reflexive trigger's target is chosen only once it is paid (CR 603.12),
/// so declining chooses no target. Ant-Man and Ty Lee print the same shape with other costs and effects.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOU_ATTACK,
        |g, item| effects::may_pay_then_when_you_do(g, item, &CARD, cost("{1}{R}"), &PAY),
        "Whenever you attack, you may pay {1}{R}. When you do, target creature can't block this turn.",
    )],
    delayed: &[delayed_trigger(effects::first_target_cant_block_this_turn, "When you do, target creature can't block this turn.")
        .targets(&[targets::CREATURE])],
    ..oracle::LABYRINTH_ADVERSARY
};
