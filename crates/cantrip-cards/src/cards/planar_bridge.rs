use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{8}, {T}"), library::search_for_a_permanent_card_to_battlefield, "{8}, {T}: Search your library for a permanent card, put it onto the battlefield, then shuffle.")],
    ..oracle::PLANAR_BRIDGE
};
