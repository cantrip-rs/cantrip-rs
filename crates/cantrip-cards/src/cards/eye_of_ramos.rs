use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{T}: Add {U}." and "Sacrifice this artifact: Add {U}." (CR 605.1a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::U), "{T}: Add {U}."),
        mana_ability(SACRIFICE_THIS, add(Mana::U), "Sacrifice this artifact: Add {U}."),
    ],
    ..oracle::EYE_OF_RAMOS
};
