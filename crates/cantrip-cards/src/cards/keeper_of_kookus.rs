use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{R}"),
        effects::this_gains_protection_from_color::<{ Color::Red as u8 }>,
        "{R}: This creature gains protection from red until end of turn.",
    )],
    ..oracle::KEEPER_OF_KOOKUS
};
