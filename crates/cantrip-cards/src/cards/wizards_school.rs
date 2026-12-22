use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(cost("{1}, {T}"), add(Mana::U), "{1}, {T}: Add {U}."),
        mana_ability(cost("{2}, {T}"), add_one_of(&[Color::White, Color::Black]), "{2}, {T}: Add {W} or {B}."),
    ],
    ..oracle::WIZARDS_SCHOOL
};
