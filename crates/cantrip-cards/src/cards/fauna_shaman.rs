use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{G}, {T}").and(discard(1, targets::filters::creature)),
        library::search_for_a_creature_card_to_hand,
        "{G}, {T}, Discard a creature card: Search your library for a creature card, reveal it, put it into your hand, then shuffle.",
    )],
    ..oracle::FAUNA_SHAMAN
};
