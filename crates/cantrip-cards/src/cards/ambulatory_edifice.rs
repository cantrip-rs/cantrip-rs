use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// What the payment asks: paying 2 life leads to a reflexive trigger that gives the target creature -1/-1.
const ASK: Question = Question::new(
    "PayTwoLifeForShrink",
    "pay 2 life to have a target creature get -1/-1 until end of turn?",
    "When you do, a creature is chosen and gets -1/-1",
    "Pay 2 life",
    "Don't pay",
);

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        |g, item| effects::may_pay_then_when_you_do(g, item, &CARD, life(2), &ASK),
        "When this creature enters, you may pay 2 life. When you do, target creature gets -1/-1 until end of turn.",
    )],
    delayed: &[delayed_trigger(
        effects::target_creature_gets::<-1, -1>,
        "When you do, target creature gets -1/-1 until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::AMBULATORY_EDIFICE
};
