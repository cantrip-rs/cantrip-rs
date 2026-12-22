use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{6}, {T}"), library::search_for_a_card_to_hand, "{6}, {T}: Search your library for a card, put that card into your hand, then shuffle.")],
    ..oracle::PLANAR_PORTAL
};
