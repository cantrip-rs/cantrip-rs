use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever Falcon and at least two other creatures attack, put a +1/+1 counter on him and scry 1."
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKERS_DECLARED, triggers::this_and_at_least_two_others_attack),
        effects::plus_one_counter_on_this_and_scry::<1>,
        "Whenever Falcon and at least two other creatures attack, put a +1/+1 counter on him and scry 1.",
    )],
    ..oracle::FALCON_JOAQUIN_TORRES
};
