use cantrip_api::*;
use cantrip_mechanics::lands::{slow_fetch_land, sub};
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[slow_fetch_land::<{ sub(Subtype::Island) }, { sub(Subtype::Swamp) }>(
        "{T}, Sacrifice this land: Search your library for an Island or Swamp card, put it onto the battlefield, then shuffle.",
    )],
    ..oracle::BAD_RIVER
};
