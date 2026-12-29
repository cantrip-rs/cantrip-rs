use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

/// The back face, a land that enters tapped (CR 712.9, 614.1d): "This land enters tapped." "{T}: Add {G}."
pub static BACK: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[mana_ability(TAP, add(Mana::G), "{T}: Add {G}.")],
    ..oracle::TANGLED_VALE
};

/// "{T}: Add {G}." on the 1/1 Elemental creature's front face (CR 712.8).
pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add(Mana::G), "{T}: Add {G}.")],
    back: Some(&BACK),
    ..oracle::TANGLED_FLORAHEDRON
};
