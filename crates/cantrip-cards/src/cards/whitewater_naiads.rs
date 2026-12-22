use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Constellation — Whenever this creature or another enchantment you control enters, target creature can't be blocked this turn."
    // (CR 603.6a, 700.7, 611.2a, 113.12)
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_types_you_control_enters::<{ triggers::types::ENCHANTMENT }>),
        effects::target_creature_cant_be_blocked_this_turn,
        "Constellation — Whenever this creature or another enchantment you control enters, target creature can't be blocked this turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::WHITEWATER_NAIADS
};
