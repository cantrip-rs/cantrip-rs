use cantrip_api::*;
use cantrip_mechanics::lands::{panorama, sub};
use cantrip_oracle as oracle;

/// "{T}: Add {C}." and "{1}, {T}, Sacrifice this land: Search your library for a basic Mountain,
/// Forest, or Plains card, put it onto the battlefield tapped, then shuffle."
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        panorama::<{ sub(Subtype::Mountain) }, { sub(Subtype::Forest) }, { sub(Subtype::Plains) }>(
            "{1}, {T}, Sacrifice this land: Search your library for a basic Mountain, Forest, or Plains card, put it onto the battlefield tapped, then shuffle.",
        ),
    ],
    ..oracle::NAYA_PANORAMA
};
