use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(cost("{1}, {T}"), add(Mana::W), "{1}, {T}: Add {W}."),
        mana_ability(cost("{2}, {T}"), add_one_of(&[Color::Green, Color::Blue]), "{2}, {T}: Add {G} or {U}."),
    ],
    ..oracle::AYSEN_ABBEY
};
