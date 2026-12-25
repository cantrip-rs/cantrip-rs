use cantrip_api::*;
use cantrip_mechanics::{delayed, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], delayed::exile_target_then_return_at_next_end_step_0),
    delayed: &[delayed_trigger(
        delayed::return_exiled_with_a_plus_one_counter,
        "At the beginning of the next end step, return that card to the battlefield under its owner's control with a +1/+1 counter on it.",
    )],
    ..oracle::OTHERWORLDLY_JOURNEY
};
