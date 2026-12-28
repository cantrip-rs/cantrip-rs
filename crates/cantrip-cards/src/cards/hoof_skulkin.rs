use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}"), effects::target_creature_gets::<1, 1>, "{3}: Target green creature gets +1/+1 until end of turn.")
        .targets(&[targets::creature_of_color::<{ Color::Green as u8 }>()])],
    ..oracle::HOOF_SKULKIN
};
