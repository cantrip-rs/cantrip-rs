use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, sacrifice it unless you discard a card at random." (CR 608.2c, 118.12, 701.21a): the
/// controller pays by discarding a card chosen at random, or the creature is sacrificed (`effects::sacrifice_this_unless_pay`).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        |g, item| effects::sacrifice_this_unless_pay(g, item, discard_cards_at_random(1)),
        "When this creature enters, sacrifice it unless you discard a card at random.",
    )],
    ..oracle::MINOTAUR_EXPLORER
};
