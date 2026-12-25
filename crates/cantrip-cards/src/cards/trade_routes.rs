use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets::{self, filters};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}"), effects::return_first_target_to_hand, "{1}: Return target land you control to its owner's hand.")
            .targets(&[targets::LAND_YOU_CONTROL]),
        ability(
            cost("{1}").and(discard(1, filters::land)),
            |g, item| effects::draw(g, item, 1),
            "{1}, Discard a land card: Draw a card.",
        ),
    ],
    ..oracle::TRADE_ROUTES
};
