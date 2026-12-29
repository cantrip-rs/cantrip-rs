use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{T}: Add {G}." and "Sacrifice this artifact: Add {G}." (CR 605.1a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::G), "{T}: Add {G}."),
        mana_ability(SACRIFICE_THIS, add(Mana::G), "Sacrifice this artifact: Add {G}."),
    ],
    ..oracle::HORN_OF_RAMOS
};
