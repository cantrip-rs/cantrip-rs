use cantrip_api::*;
use cantrip_mechanics::{lands, mana, metalcraft};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(
            TAP,
            add_by(mana::add_for_each_subtype_you_control::<{ Mana::C as u8 }, { lands::sub(Subtype::Urzas) }>),
            "Metalcraft — {T}: Add {C} for each Urza's land you control. Activate only if you control three or more artifacts.",
        )
        .condition(metalcraft),
    ],
    ..oracle::URZAS_WORKSHOP
};
