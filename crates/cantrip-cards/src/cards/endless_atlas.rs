use cantrip_api::*;
use cantrip_mechanics::{effects, lands};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}, {T}"), |g, item| effects::draw(g, item, 1), "{2}, {T}: Draw a card. Activate only if you control three or more lands with the same name.")
        .condition(|q, asker| lands::controls_three_lands_with_the_same_name(q, asker.controller))],
    ..oracle::ENDLESS_ATLAS
};
