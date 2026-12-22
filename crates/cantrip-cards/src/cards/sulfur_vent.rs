use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::B), "{T}: Add {B}."),
        mana_ability(TAP.and(SACRIFICE_THIS), add_each(&[Mana::U, Mana::R]), "{T}, Sacrifice this land: Add {U}{R}."),
    ],
    enters: Some(mana::enters_tapped),
    ..oracle::SULFUR_VENT
};
