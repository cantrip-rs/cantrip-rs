use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(cost("{1}, {T}"), add(Mana::G), "{1}, {T}: Add {G}."),
        mana_ability(cost("{2}, {T}"), add_one_of(&[Color::Red, Color::White]), "{2}, {T}: Add {R} or {W}."),
    ],
    ..oracle::AN_HAVVA_TOWNSHIP
};
