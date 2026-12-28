use cantrip_api::*;
use cantrip_mechanics::{copy, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast an instant or sorcery spell, you may pay {3}. If you do, copy that spell. You may choose new targets for the
/// copy" (CR 707.10, 118.12): the trigger is asked as the spell is cast, and the payment is asked as it resolves (CR 608.2d); a spell
/// another player casts does not count.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::INSTANT_OR_SORCERY_YOU_CAST,
        |g, item| copy::may_pay_then_copy_the_cast_spell(g, item, cost("{3}")),
        "Whenever you cast an instant or sorcery spell, you may pay {3}. If you do, copy that spell. You may choose new targets for the copy.",
    )],
    ..oracle::MIRARI
};
