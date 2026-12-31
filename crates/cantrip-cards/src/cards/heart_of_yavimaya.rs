use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(lands::enters_if_you_sacrifice_a::<{ lands::sub(Subtype::Forest) }>),
    abilities: &[
        mana_ability(TAP, add(Mana::G), "{T}: Add {G}."),
        ability(TAP, effects::target_creature_gets::<1, 1>, "{T}: Target creature gets +1/+1 until end of turn.").targets(&[targets::CREATURE]),
    ],
    ..oracle::HEART_OF_YAVIMAYA
};
