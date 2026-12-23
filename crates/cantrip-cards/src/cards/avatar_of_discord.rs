use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, sacrifice it unless you discard two cards." (CR 608.2c, 118.12, 701.9): the controller
/// pays by discarding two cards, or the creature is sacrificed (`effects::sacrifice_this_unless_pay`).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        |g, item| effects::sacrifice_this_unless_pay(g, item, discard_cards(2)),
        "When this creature enters, sacrifice it unless you discard two cards.",
    )],
    ..oracle::AVATAR_OF_DISCORD
};
