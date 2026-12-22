use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::Black, Color::Green, Color::Blue]), "{T}: Add {B}, {G}, or {U}."),
    ],
    ..oracle::URBORG_ELF
};
