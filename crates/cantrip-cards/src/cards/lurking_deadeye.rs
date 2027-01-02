use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, destroy target creature that was dealt damage this turn." (CR 603.6a, 701.8): a creature with damage
/// dealt to it earlier this turn. A creature with no damage this turn is not a legal target.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::destroy_first_target,
        "When this creature enters, destroy target creature that was dealt damage this turn.",
    )
    .targets(&[targets::CREATURE_THAT_WAS_DEALT_DAMAGE_THIS_TURN])],
    ..oracle::LURKING_DEADEYE
};
