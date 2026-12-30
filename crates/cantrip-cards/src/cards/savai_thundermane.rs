use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Pay", "pay {cost} so this creature deals 2 damage to target creature and you gain 2 life?", "", "Pay {cost}", "Don't pay");

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CYCLE_A_CARD,
        |g, item| effects::may_pay_then_when_you_do(g, item, &CARD, cost("{2}"), &PAY),
        "Whenever you cycle a card, you may pay {2}. When you do, this creature deals 2 damage to target creature and you gain 2 life.",
    )],
    // "When you do, this creature deals 2 damage to target creature and you gain 2 life." (CR 120.3, 119.3, 603.12): the damage
    // comes from this creature, and the life to its controller; the reflexive trigger chooses its target when it is put on the stack.
    delayed: &[delayed_trigger(
        |g, item| effects::damage_target_and_gain_life(g, item, 2, 2),
        "When you do, this creature deals 2 damage to target creature and you gain 2 life.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::SAVAI_THUNDERMANE
};
