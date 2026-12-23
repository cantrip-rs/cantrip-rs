use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, sacrifice it unless you sacrifice three Forests." (CR 608.2c, 118.12, 701.21a): the
/// controller pays by sacrificing three Forests, or the creature is sacrificed (`effects::sacrifice_this_unless_pay`).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        |g, item| {
            effects::sacrifice_this_unless_pay(
                g,
                item,
                sacrifice(3, targets::filters::land_type::<{ lands::sub(Subtype::Forest) }>),
            )
        },
        "When this creature enters, sacrifice it unless you sacrifice three Forests.",
    )],
    ..oracle::PRIMEVAL_FORCE
};
