use cantrip_api::*;
use cantrip_mechanics::{effects, protection, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[protection::from::<{ Color::Red as u8 }>("Protection from red")],
    abilities: &[ability(
        cost("{W}"),
        effects::target_gains_protection_from_color::<{ Color::Red as u8 }>,
        "{W}: Target creature gains protection from red until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::CRIMSON_ACOLYTE
};
