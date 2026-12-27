use cantrip_api::*;
use cantrip_mechanics::lands::{panorama, sub};
use cantrip_oracle as oracle;

/// "{T}: Add {C}." and "{1}, {T}, Sacrifice this land: Search your library for a basic Island,
/// Swamp, or Mountain card, put it onto the battlefield tapped, then shuffle."
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        panorama::<{ sub(Subtype::Island) }, { sub(Subtype::Swamp) }, { sub(Subtype::Mountain) }>(
            "{1}, {T}, Sacrifice this land: Search your library for a basic Island, Swamp, or Mountain card, put it onto the battlefield tapped, then shuffle.",
        ),
    ],
    ..oracle::GRIXIS_PANORAMA
};
