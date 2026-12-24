use cantrip_api::*;
use cantrip_mechanics::copy;
use cantrip_oracle as oracle;

/// "{3}, {T}: Create a token that's a copy of this creature." (CR 602.2, 707.2): the token copies what this creature is as the
/// ability resolves (its copiable values, as last it existed on the battlefield), none of its counters or other effects; and it has
/// this ability too.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}").and(TAP),
        |g, item| copy::create_token_copy_of_it(g, item, |_, values| values),
        "{3}, {T}: Create a token that's a copy of this creature.",
    )],
    ..oracle::MYR_PROPAGATOR
};
