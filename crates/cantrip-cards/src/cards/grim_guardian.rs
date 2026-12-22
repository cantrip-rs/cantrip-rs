use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Constellation — Whenever this creature or another enchantment you control enters, each opponent loses 1 life." (CR 603.6a, 700.7,
    // 119.3)
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_types_you_control_enters::<{ triggers::types::ENCHANTMENT }>),
        effects::each_opponent_loses_1_life,
        "Constellation — Whenever this creature or another enchantment you control enters, each opponent loses 1 life.",
    )],
    ..oracle::GRIM_GUARDIAN
};
