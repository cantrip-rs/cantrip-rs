use cantrip_api::*;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(TAP, add(Mana::W), "{T}: Add {W}. Activate only if you control an Island.").condition(statics::you_control_a::<{ lands::sub(Subtype::Island) }>),
        mana_ability(TAP, add(Mana::U), "{T}: Add {U}. Activate only if you control a Plains.").condition(statics::you_control_a::<{ lands::sub(Subtype::Plains) }>),
    ],
    ..oracle::NIMBUS_MAZE
};
