use cantrip_api::*;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(TAP, add_one_of(&[Color::White, Color::Black]), "{T}: Add {W} or {B}. Activate only if you control a Swamp.")
            .condition(statics::you_control_a::<{ lands::sub(Subtype::Swamp) }>),
    ],
    ..oracle::TAINTED_FIELD
};
