use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Constellation — Whenever this creature or another enchantment you control enters, target player mills two cards." (CR 603.6a,
    // 700.7, 701.17a)
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_types_you_control_enters::<{ triggers::types::ENCHANTMENT }>),
        effects::target_player_mills::<2>,
        "Constellation — Whenever this creature or another enchantment you control enters, target player mills two cards.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::THASSAS_DEVOURER
};
