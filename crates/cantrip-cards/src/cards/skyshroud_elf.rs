use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{T}: Add {G}." and "{1}: Add {R} or {W}." (CR 605.1a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::G), "{T}: Add {G}."),
        mana_ability(cost("{1}"), add_one_of(&[Color::Red, Color::White]), "{1}: Add {R} or {W}."),
    ],
    ..oracle::SKYSHROUD_ELF
};
