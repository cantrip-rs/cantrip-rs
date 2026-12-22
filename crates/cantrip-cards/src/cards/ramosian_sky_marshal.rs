use cantrip_api::*;
use cantrip_mechanics::{library, lands};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{7}, {T}"),
        library::search_for_a_subtype_permanent_to_battlefield::<{ lands::sub(Subtype::Rebel) }, 6>,
        "{7}, {T}: Search your library for a Rebel permanent card with mana value 6 or less, put it onto the battlefield, then shuffle.",
    )],
    ..oracle::RAMOSIAN_SKY_MARSHAL
};
