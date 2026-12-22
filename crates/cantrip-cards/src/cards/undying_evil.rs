use cantrip_api::*;
use cantrip_mechanics::{delayed, targets, undying};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], delayed::first_target_gains_its_delayed_ability_until_end_of_turn),
    delayed: &[undying::trigger(
        "Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)",
    )],
    ..oracle::UNDYING_EVIL
};
