use cantrip_api::*;
use cantrip_mechanics::lands::{slow_fetch_land, sub};
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

/// "This land enters tapped." and "{T}, Sacrifice this land: Search your library for a Mountain or
/// Forest card, put it onto the battlefield, then shuffle."
pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[slow_fetch_land::<{ sub(Subtype::Mountain) }, { sub(Subtype::Forest) }>(
        "{T}, Sacrifice this land: Search your library for a Mountain or Forest card, put it onto the battlefield, then shuffle.",
    )],
    ..oracle::MOUNTAIN_VALLEY
};
