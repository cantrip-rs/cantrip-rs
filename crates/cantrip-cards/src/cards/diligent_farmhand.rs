use cantrip_api::*;
use cantrip_mechanics::{graveyards, lands};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{G}").and(SACRIFICE_THIS),
        |g, item| lands::search_basic_land_to_battlefield(g, item.controller, item.object, true),
        "{1}{G}, Sacrifice this creature: Search your library for a basic land card, put that card onto the battlefield tapped, then shuffle.",
    )],
    // Muscle Burst reads this ability as it counts (`graveyards::cards_counted_as_named`).
    statics: &[graveyards::COUNTED_AS_MUSCLE_BURST],
    ..oracle::DILIGENT_FARMHAND
};
