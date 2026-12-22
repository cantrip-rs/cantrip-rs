use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::White, Color::Blue, Color::Black]), "{T}: Add {W}, {U}, or {B}."),
    ],
    ..oracle::OBELISK_OF_ESPER
};
