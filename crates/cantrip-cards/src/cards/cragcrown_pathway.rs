use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{T}: Add {G}." (CR 712.9: the back face of a modal double-faced card, played as a land.)
pub static BACK: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add(Mana::G), "{T}: Add {G}.")],
    ..oracle::TIMBERCROWN_PATHWAY
};

/// "{T}: Add {R}."
pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add(Mana::R), "{T}: Add {R}.")],
    back: Some(&BACK),
    ..oracle::CRAGCROWN_PATHWAY
};
