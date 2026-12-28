use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature becomes tapped, it deals 1 damage to each opponent" (CR 603.1, 120.3): each opponent, not each player,
/// so the controller is never damaged; the creature is the source (CR 120.3a).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_BECOMES_TAPPED,
        effects::damage_each_opponent_n::<1>,
        "Whenever this creature becomes tapped, it deals 1 damage to each opponent.",
    )],
    ..oracle::SPIRESIDE_INFILTRATOR
};
