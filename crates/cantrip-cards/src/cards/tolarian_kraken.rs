use cantrip_api::*;
use cantrip_mechanics::{choose, effects, targets, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Pay", "pay {cost} to tap or untap target creature?", "", "Pay {cost}", "Don't pay");

/// "Whenever you draw a card, you may pay {1}. When you do, you may tap or untap target creature." (CR 121.2, 603.2c, 603.12,
/// 118.12): the payment is asked as the trigger resolves, and the reflexive trigger is put on the stack only if it is made. The
/// reflexive trigger chooses its target as it goes on the stack, then Tap, Untap or Do nothing as it resolves.
pub static CARD: CardDef = CardDef {
    labels: choose::TAP_OR_UNTAP,
    abilities: &[triggered(
        when_asked(EventMask::DREW, triggers::you_draw_a_card),
        |g, item| effects::may_pay_then_when_you_do(g, item, &CARD, cost("{1}"), &PAY),
        "Whenever you draw a card, you may pay {1}. When you do, you may tap or untap target creature.",
    )],
    delayed: &[delayed_trigger(
        |g, item| {
            let card = g.card_id(&CARD);
            choose::may_tap_or_untap_target(g, item, card)
        },
        "When you do, you may tap or untap target creature.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::TOLARIAN_KRAKEN
};
