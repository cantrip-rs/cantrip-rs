use cantrip_api::*;
use cantrip_mechanics::{library, lands, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{T}").and(sacrifice(1, targets::filters::land)),
        library::search_for_a_subtype_permanent_to_battlefield::<{ lands::sub(Subtype::Mercenary) }, 2>,
        "{T}, Sacrifice a land: Search your library for a Mercenary permanent card with mana value 2 or less, put it onto the battlefield, then shuffle.",
    )],
    ..oracle::BOG_GLIDER
};
