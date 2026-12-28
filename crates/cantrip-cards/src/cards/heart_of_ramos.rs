use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{T}: Add {R}." and "Sacrifice this artifact: Add {R}." (CR 605.1a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::R), "{T}: Add {R}."),
        mana_ability(SACRIFICE_THIS, add(Mana::R), "Sacrifice this artifact: Add {R}."),
    ],
    ..oracle::HEART_OF_RAMOS
};
