use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{T}: Add {W}." and "Sacrifice this artifact: Add {W}." (CR 605.1a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::W), "{T}: Add {W}."),
        mana_ability(SACRIFICE_THIS, add(Mana::W), "Sacrifice this artifact: Add {W}."),
    ],
    ..oracle::TOOTH_OF_RAMOS
};
