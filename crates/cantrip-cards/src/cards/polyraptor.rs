use cantrip_api::*;
use cantrip_mechanics::{copy, triggers::THIS_TAKES_DAMAGE};
use cantrip_oracle as oracle;

/// "create a token that's a copy of this creature" (CR 707.2, 111.1): the copy is made from this creature's copiable values as
/// they last existed, so a lethal hit still makes it (CR 113.7a, 608.2h). Enrage: CR 207.2c, 603.2c, 510.2.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_TAKES_DAMAGE,
        |g, item| copy::create_token_copy_of_it(g, item, |_, values| values),
        "Enrage \u{2014} Whenever this creature is dealt damage, create a token that's a copy of this creature.",
    )],
    ..oracle::POLYRAPTOR
};
