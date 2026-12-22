use cantrip_api::*;
use cantrip_mechanics::lands::{panorama, sub};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        panorama::<{ sub(Subtype::Forest) }, { sub(Subtype::Plains) }, { sub(Subtype::Island) }>(
            "{1}, {T}, Sacrifice this land: Search your library for a basic Forest, Plains, or Island card, put it onto the battlefield tapped, then shuffle.",
        ),
    ],
    ..oracle::BANT_PANORAMA
};
