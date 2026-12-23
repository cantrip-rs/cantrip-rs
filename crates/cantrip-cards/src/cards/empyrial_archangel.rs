use cantrip_api::*;
use cantrip_mechanics::replacements::{damage_to_you, dealt_to_this_creature_instead};
use cantrip_oracle as oracle;

/// "All damage that would be dealt to you is dealt to this creature instead" (CR 614.1a, 614.9): the same source deals the same damage
/// to it. Nothing is targeted, so its shroud doesn't matter (CR 702.18a).
pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Damage,
        damage_to_you,
        dealt_to_this_creature_instead,
        "damage that would be dealt to you is dealt to this creature instead",
    )],
    ..oracle::EMPYRIAL_ARCHANGEL
};
