use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature and at least two other creatures attack, put a +1/+1 counter on this creature" (CR 122.1).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKERS_DECLARED, triggers::this_and_at_least_two_others_attack),
        effects::plus_one_counter_on_this,
        "Whenever this creature and at least two other creatures attack, put a +1/+1 counter on this creature.",
    )],
    ..oracle::MAKESHIFT_BATTALION
};
