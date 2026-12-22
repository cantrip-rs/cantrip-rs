use cantrip_api::*;
use cantrip_mechanics::lands::{slow_fetch_land, sub};
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[slow_fetch_land::<{ sub(Subtype::Plains) }, { sub(Subtype::Island) }>(
        "{T}, Sacrifice this land: Search your library for a Plains or Island card, put it onto the battlefield, then shuffle.",
    )],
    ..oracle::FLOOD_PLAIN
};
