use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, sacrifice it unless you sacrifice an artifact." (CR 608.2c, 118.12, 701.21a): the
/// controller pays by sacrificing an artifact, or the creature is sacrificed (`effects::sacrifice_this_unless_pay`).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        |g, item| effects::sacrifice_this_unless_pay(g, item, sacrifice(1, targets::filters::artifact)),
        "When this creature enters, sacrifice it unless you sacrifice an artifact.",
    )],
    ..oracle::VULSHOK_WAR_BOAR
};
