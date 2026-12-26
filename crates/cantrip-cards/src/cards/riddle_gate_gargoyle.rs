use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::{THIS_ENTERS, YOU_ATTACK}};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("PayEnergy", "pay {cost} so target creature you control gains lifelink?", "", "Pay {cost}", "Don't pay");

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::you_get_energy::<3>, "When this creature enters, you get {E}{E}{E} (three energy counters)."),
        triggered(
            YOU_ATTACK,
            |g, item| effects::may_pay_then_when_you_do(g, item, &CARD, Cost::pay_energy(2), &PAY),
            "Whenever you attack, you may pay {E}{E}. When you do, target creature you control gains lifelink until end of turn.",
        ),
    ],
    delayed: &[delayed_trigger(
        effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Lifelink]).0 }>,
        "When you do, target creature you control gains lifelink until end of turn.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::RIDDLE_GATE_GARGOYLE
};
