use cantrip_api::*;
use cantrip_mechanics::{combat, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_types_you_control_enters::<{ triggers::types::ENCHANTMENT }>),
        combat::target_creature_must_be_blocked_this_turn,
        "Constellation — Whenever this creature or another enchantment you control enters, target creature must be blocked this turn if able.",
    )
    .targets(&[targets::CREATURE])],
    lasting_rules: &[LastingRule { text: "It must be blocked this turn if able.", ..combat::MUST_BE_BLOCKED_THIS_TURN }],
    ..oracle::GOLDENHIDE_OX
};
