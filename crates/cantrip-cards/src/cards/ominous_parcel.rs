use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{2}, {T}").and(SACRIFICE_THIS),
            |g, item| lands::search_basic_land_to_hand(g, item.controller, item.object),
            "{2}, {T}, Sacrifice this artifact: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.",
        ),
        ability(
            cost("{5}, {T}").and(SACRIFICE_THIS),
            effects::damage_first_target::<4>,
            "{5}, {T}, Sacrifice this artifact: It deals 4 damage to target creature.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::OMINOUS_PARCEL
};
