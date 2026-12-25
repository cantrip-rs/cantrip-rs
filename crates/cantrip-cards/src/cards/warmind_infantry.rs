use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature and at least two other creatures attack, this creature gets +2/+0 until end of turn" (CR 611.2a).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKERS_DECLARED, triggers::this_and_at_least_two_others_attack),
        effects::this_gets::<2, 0>,
        "Whenever this creature and at least two other creatures attack, this creature gets +2/+0 until end of turn.",
    )],
    ..oracle::WARMIND_INFANTRY
};
