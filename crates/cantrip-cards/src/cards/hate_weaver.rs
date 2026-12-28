use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}"), effects::target_creature_gets::<1, 0>, "{2}: Target blue or red creature gets +1/+0 until end of turn.")
        .targets(&[targets::creature_of_either_color::<{ Color::Blue as u8 }, { Color::Red as u8 }>()])],
    ..oracle::HATE_WEAVER
};
