use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::Blue, Color::Black, Color::Red]), "{T}: Add {U}, {B}, or {R}."),
    ],
    ..oracle::OBELISK_OF_GRIXIS
};
