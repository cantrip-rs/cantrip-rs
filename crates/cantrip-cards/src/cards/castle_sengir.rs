use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(cost("{1}, {T}"), add(Mana::B), "{1}, {T}: Add {B}."),
        mana_ability(cost("{2}, {T}"), add_one_of(&[Color::Blue, Color::Red]), "{2}, {T}: Add {U} or {R}."),
    ],
    ..oracle::CASTLE_SENGIR
};
