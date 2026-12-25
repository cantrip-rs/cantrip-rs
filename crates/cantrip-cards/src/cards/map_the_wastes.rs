use cantrip_api::*;
use cantrip_mechanics::{bolster, lands};
use cantrip_oracle as oracle;

/// "Search your library for a basic land card, put it onto the battlefield tapped, then shuffle. Bolster 1."
pub static CARD: CardDef = CardDef {
    spell: spell(&[], |g, item| {
        lands::search_basic_land_to_battlefield(g, item.controller, item.object, true)?;
        bolster::effect::<1>(g, item)
    }),
    ..oracle::MAP_THE_WASTES
};
