use cantrip_api::*;
use cantrip_mechanics::{effects, unearth};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}").and(SACRIFICE_THIS), |g, item| effects::draw(g, item, 1), "{2}, Sacrifice this creature: Draw a card."),
        unearth::ability(mana("{U}"), "Unearth {U}"),
    ],
    delayed: &[unearth::EXILE],
    ..oracle::COMBAT_COURIER
};
