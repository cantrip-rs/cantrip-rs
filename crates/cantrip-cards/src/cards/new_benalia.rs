use cantrip_api::*;
use cantrip_mechanics::{lands, mana};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        lands::SCRY_LAND,
        mana_ability(TAP, add(Mana::W), "{T}: Add {W}."),
    ],
    ..oracle::NEW_BENALIA
};
