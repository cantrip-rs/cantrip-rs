use cantrip_api::*;
use cantrip_mechanics::{effects, mana};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::Blue, Color::Red]), "{T}: Add {U} or {R}."),
        ability(cost("{4}, {T}"), effects::scry_one, "{4}, {T}: Scry 1."),
    ],
    ..oracle::PRISMARI_CAMPUS
};
