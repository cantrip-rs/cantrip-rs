use cantrip_api::*;
use cantrip_mechanics::{copy, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player, create a token that's a copy of this creature." (CR 510.2, 603.2,
/// 111.1, 707.2): the token copies what this creature is as the ability resolves, as Mist Syndicate Naga's copy does, and it has
/// this ability too.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        |g, item| copy::create_token_copy_of_it(g, item, |_, values| values),
        "Whenever this creature deals combat damage to a player, create a token that's a copy of this creature.",
    )],
    ..oracle::GIANT_ADEPHAGE
};
