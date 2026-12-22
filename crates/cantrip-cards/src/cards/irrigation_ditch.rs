use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::W), "{T}: Add {W}."),
        mana_ability(TAP.and(SACRIFICE_THIS), add_each(&[Mana::G, Mana::U]), "{T}, Sacrifice this land: Add {G}{U}."),
    ],
    enters: Some(mana::enters_tapped),
    ..oracle::IRRIGATION_DITCH
};
