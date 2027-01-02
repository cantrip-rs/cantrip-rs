use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::may_destroy_first_target,
            "When this creature enters, if you control two or more Mountains, you may destroy target artifact.",
        )
        .targets(&[targets::ARTIFACT])
        .condition(triggers::you_control_two_or_more::<{ lands::sub(Subtype::Mountain) }>),
        triggered(
            triggers::THIS_ENTERS,
            effects::may_destroy_first_target,
            "When this creature enters, if you control two or more Plains, you may destroy target enchantment.",
        )
        .targets(&[targets::ENCHANTMENT])
        .condition(triggers::you_control_two_or_more::<{ lands::sub(Subtype::Plains) }>),
    ],
    ..oracle::DUERGAR_HEDGE_MAGE
};
