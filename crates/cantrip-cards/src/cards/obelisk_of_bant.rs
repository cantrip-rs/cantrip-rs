use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(
        TAP,
        add_one_of(&[Color::Green, Color::White, Color::Blue]),
        "{T}: Add {G}, {W}, or {U}.",
    ),
    ],
    ..oracle::OBELISK_OF_BANT
};
