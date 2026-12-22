use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

/// "Put target artifact, creature, or enchantment on the bottom of its owner's library." Miracle {W} (CR 702.94a) is the
/// core's: the first card drawn in a turn may be cast for it. The target goes to its owner's library (CR 400.7).
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(targets::artifact_creature_or_enchantment_filter)], library::put_first_target_on_the_bottom),
    miracle: Some(mana("{W}")),
    ..oracle::BANISHING_STROKE
};
