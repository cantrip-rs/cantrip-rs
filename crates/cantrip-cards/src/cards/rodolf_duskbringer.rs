use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Pay", "pay {cost}?", "When you do, return a creature card from your graveyard to the battlefield", "Pay {cost}", "Don't pay");

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_GAIN_LIFE,
            effects::this_gains_indestructible,
            "Whenever you gain life, Rodolf Duskbringer gains indestructible until end of turn.",
        ),
        triggered(
            triggers::YOUR_END_STEP,
            |g, item| effects::may_pay_then_when_you_do(g, item, &CARD, cost("{1}{W/B}"), &PAY),
            "At the beginning of your end step, you may pay {1}{W/B}. When you do, return target creature card with mana value X or less from your graveyard to the battlefield, where X is the amount of life you gained this turn.",
        ),
    ],
    // The target is chosen after the payment, as this goes on the stack (CR 603.12, 603.3d).
    delayed: &[delayed_trigger(
        effects::return_first_target_to_battlefield,
        "When you do, return target creature card with mana value X or less from your graveyard to the battlefield, where X is the amount of life you gained this turn.",
    )
    .targets(&[target(targets::creature_card_in_your_graveyard_up_to_life_gained_this_turn)])],
    ..oracle::RODOLF_DUSKBRINGER
};
