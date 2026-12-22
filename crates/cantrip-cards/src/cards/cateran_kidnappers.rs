use cantrip_api::*;
use cantrip_mechanics::{library, lands};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}, {T}"),
        library::search_for_a_subtype_permanent_to_battlefield::<{ lands::sub(Subtype::Mercenary) }, 3>,
        "{3}, {T}: Search your library for a Mercenary permanent card with mana value 3 or less, put it onto the battlefield, then shuffle.",
    )],
    ..oracle::CATERAN_KIDNAPPERS
};
