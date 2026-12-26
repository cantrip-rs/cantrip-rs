use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever Tajic and at least two other creatures attack, Tajic gets +5/+5 until end of turn" (CR 611.2a).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKERS_DECLARED, triggers::this_and_at_least_two_others_attack),
        effects::this_gets::<5, 5>,
        "Whenever Tajic and at least two other creatures attack, Tajic gets +5/+5 until end of turn.",
    )],
    ..oracle::TAJIC_BLADE_OF_THE_LEGION
};
