use cantrip_api::*;
use cantrip_mechanics::{prevention, targets, triggers};
use cantrip_oracle as oracle;

/// "Constellation — Whenever this creature or another enchantment you control enters, prevent all damage that would be dealt to
/// target creature this turn." (CR 615.1): the damage dealt to it, combat damage or not; what it deals itself is not prevented.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_types_you_control_enters::<{ triggers::types::ENCHANTMENT }>),
        prevention::all_to_target_this_turn,
        "Constellation — Whenever this creature or another enchantment you control enters, prevent all damage that would be dealt to target creature this turn.",
    )
    .targets(&[targets::CREATURE])],
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent all damage that would be dealt to target creature this turn.")],
    ..oracle::HARVESTGUARD_ALSEIDS
};
