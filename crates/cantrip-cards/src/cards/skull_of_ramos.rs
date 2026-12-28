use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{T}: Add {B}." and "Sacrifice this artifact: Add {B}." (CR 605.1a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::B), "{T}: Add {B}."),
        mana_ability(SACRIFICE_THIS, add(Mana::B), "Sacrifice this artifact: Add {B}."),
    ],
    ..oracle::SKULL_OF_RAMOS
};
