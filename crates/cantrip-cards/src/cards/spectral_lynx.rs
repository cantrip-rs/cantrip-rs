use cantrip_api::*;
use cantrip_mechanics::{protection, regenerate};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{B}"), regenerate::this_effect, "{B}: Regenerate this creature.")],
    statics: &[protection::from::<{ Color::Green as u8 }>("Protection from green")],
    ..oracle::SPECTRAL_LYNX
};
