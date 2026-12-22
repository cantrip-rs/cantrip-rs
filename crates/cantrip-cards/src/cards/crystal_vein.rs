use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(TAP.and(SACRIFICE_THIS), add_n(Mana::C, 2), "{T}, Sacrifice this land: Add {C}{C}."),
    ],
    ..oracle::CRYSTAL_VEIN
};
