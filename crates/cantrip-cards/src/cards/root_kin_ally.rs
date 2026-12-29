use cantrip_api::*;
use cantrip_mechanics::{effects, untapped_creature_you_control};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        tap_untapped(2, untapped_creature_you_control),
        effects::this_gets::<2, 2>,
        "Tap two untapped creatures you control: This creature gets +2/+2 until end of turn.",
    )],
    ..oracle::ROOT_KIN_ALLY
};
