use cantrip_api::*;
use cantrip_mechanics::{effects, protection, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[protection::from::<{ Color::Black as u8 }>("Protection from black")],
    abilities: &[ability(
        cost("{W}"),
        effects::target_gains_protection_from_color::<{ Color::Black as u8 }>,
        "{W}: Target creature gains protection from black until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::OBSIDIAN_ACOLYTE
};
