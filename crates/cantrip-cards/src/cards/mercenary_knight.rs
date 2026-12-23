use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, sacrifice it unless you discard a creature card." (CR 608.2c, 118.12, 701.21a): the controller
/// pays by discarding a creature card, or the creature is sacrificed (`effects::sacrifice_this_unless_pay`).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        |g, item| effects::sacrifice_this_unless_pay(g, item, discard(1, targets::filters::creature)),
        "When this creature enters, sacrifice it unless you discard a creature card.",
    )],
    ..oracle::MERCENARY_KNIGHT
};
