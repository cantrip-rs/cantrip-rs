use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::target_creature_gets::<-2, 0>, "{T}: Target red or green creature gets -2/-0 until end of turn.")
        .targets(&[targets::creature_of_either_color::<{ Color::Red as u8 }, { Color::Green as u8 }>()])],
    ..oracle::WILDERNESS_HYPNOTIST
};
