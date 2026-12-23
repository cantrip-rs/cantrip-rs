use cantrip_api::*;
use cantrip_mechanics::{effects, learn};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "{T}: You gain 1 life." (CR 119.3): a {T} cost is not paid by a creature that has not been under its controller's
        // control continuously since their most recent turn began (CR 302.6, 602.5a).
        ability(TAP, |g, item| effects::gain_life(g, item, 1), "{T}: You gain 1 life."),
        // "{2}, Sacrifice this creature: Learn." (CR 701.48a): the sacrifice is part of the cost, so the creature is in the
        // graveyard before learn happens.
        ability(cost("{2}").and(SACRIFICE_THIS), learn::learn, "{2}, Sacrifice this creature: Learn."),
    ],
    ..oracle::OVERGROWN_ARCH
};
