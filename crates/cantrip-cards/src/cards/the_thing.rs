use cantrip_api::*;
use cantrip_mechanics::{double, effects, history, targets, triggers};
use cantrip_oracle as oracle;

/// The payment for the attack trigger: paying {R}{G}{W}{U} leads to the reflexive doubling; declining does nothing.
const PAY_FOUR_COLOURS: Question = Question::new(
    "PayRedGreenWhiteBlueToDouble",
    "pay {R}{G}{W}{U} to double the counters on permanents you control?",
    "When you do, double the number of each kind of counter on any number of target permanents you control.",
    "Pay {R}{G}{W}{U}",
    "Don't pay",
);

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            effects::counters_on_self::<{ CounterKind::PlusOne as usize }, 4>,
            "At the beginning of combat on your turn, if you've cast a noncreature spell this turn, put four +1/+1 counters on The Thing.",
        )
        .condition(history::you_cast_a_noncreature_spell_this_turn),
        triggered(
            triggers::THIS_ATTACKS,
            |g, item| effects::may_pay_then_when_you_do(g, item, &CARD, cost("{R}{G}{W}{U}"), &PAY_FOUR_COLOURS),
            "Whenever The Thing attacks, you may pay {R}{G}{W}{U}. When you do, double the number of each kind of counter on any number of target permanents you control.",
        ),
    ],
    delayed: &[delayed_trigger(
        double::each_kind_of_counter_on_each_target,
        "When you do, double the number of each kind of counter on any number of target permanents you control.",
    )
    .targets(&[targets::PERMANENT_YOU_CONTROL.between(0, TargetSpec::ANY_NUMBER)])],
    ..oracle::THE_THING
};
