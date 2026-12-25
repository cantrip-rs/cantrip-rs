use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, target creature with power 2 or less can't be blocked this turn." (CR 603.1, 509.1b). The same
/// effect as Spider-Man, Hometown Hero's enter trigger; the target is chosen as the trigger goes on the stack (CR 603.3d).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::target_creature_cant_be_blocked_this_turn,
        "When this creature enters, target creature with power 2 or less can't be blocked this turn.",
    )
    .targets(&[targets::CREATURE_WITH_POWER_2_OR_LESS])],
    ..oracle::SUBTERRANEAN_SCOUT
};
