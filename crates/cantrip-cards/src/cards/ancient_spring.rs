use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::U), "{T}: Add {U}."),
        mana_ability(TAP.and(SACRIFICE_THIS), add_each(&[Mana::W, Mana::B]), "{T}, Sacrifice this land: Add {W}{B}."),
    ],
    enters: Some(mana::enters_tapped),
    ..oracle::ANCIENT_SPRING
};
