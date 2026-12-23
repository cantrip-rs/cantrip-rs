use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, destroy target creature with a -1/-1 counter on it." (CR 603.1, 701.8a): the trigger
/// is for the controller's own upkeep only (triggers::YOUR_UPKEEP), and the target is destroyed on resolution if it is still a
/// legal target; a creature that loses its counters first, or has left, is not destroyed (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        effects::destroy_first_target,
        "At the beginning of your upkeep, destroy target creature with a -1/-1 counter on it.",
    )
    .targets(&[targets::CREATURE_WITH_A_MINUS_ONE_COUNTER])],
    ..oracle::CRUMBLING_ASHES
};
