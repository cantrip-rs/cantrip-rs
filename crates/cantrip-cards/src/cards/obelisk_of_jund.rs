use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::Black, Color::Red, Color::Green]), "{T}: Add {B}, {R}, or {G}."),
    ],
    ..oracle::OBELISK_OF_JUND
};
