use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::R), "{T}: Add {R}."),
        mana_ability(TAP.and(SACRIFICE_THIS), add_each(&[Mana::B, Mana::G]), "{T}, Sacrifice this land: Add {B}{G}."),
    ],
    enters: Some(mana::enters_tapped),
    ..oracle::GEOTHERMAL_CREVICE
};
