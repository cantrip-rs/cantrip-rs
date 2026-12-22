use cantrip_api::*;
use cantrip_mechanics::lands::{panorama, sub};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        panorama::<{ sub(Subtype::Plains) }, { sub(Subtype::Island) }, { sub(Subtype::Swamp) }>(
            "{1}, {T}, Sacrifice this land: Search your library for a basic Plains, Island, or Swamp card, put it onto the battlefield tapped, then shuffle.",
        ),
    ],
    ..oracle::ESPER_PANORAMA
};
