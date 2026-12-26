use cantrip_api::*;
use cantrip_mechanics::{copy, evolve};
use cantrip_oracle as oracle;

/// The token has evolve and this ability too, but not the counters (CR 707.2).
pub static CARD: CardDef = CardDef {
    abilities: &[
        evolve::EVOLVE,
        triggered(
            evolve::THIS_EVOLVES,
            |g, item| copy::create_token_copy_of_it(g, item, |_, values| values),
            "Whenever this creature evolves, create a token that's a copy of it.",
        ),
    ],
    ..oracle::WATCHFUL_RADSTAG
};
