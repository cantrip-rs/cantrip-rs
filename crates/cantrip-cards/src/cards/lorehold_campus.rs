use cantrip_api::*;
use cantrip_mechanics::{effects, mana};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::Red, Color::White]), "{T}: Add {R} or {W}."),
        ability(cost("{4}, {T}"), effects::scry_one, "{4}, {T}: Scry 1."),
    ],
    ..oracle::LOREHOLD_CAMPUS
};
