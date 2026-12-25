use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When Spider-Man enters, target creature with power 2 or less can't be blocked this turn." (CR 603.1, 509.1b). The target is
/// chosen as the trigger goes on the stack (CR 603.3d), and its power is read on that choice. Reach is a keyword in the JSON.
/// Crafty Pathmage's ability has the same target and effect.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::target_creature_cant_be_blocked_this_turn,
        "When Spider-Man enters, target creature with power 2 or less can't be blocked this turn.",
    )
    .targets(&[targets::CREATURE_WITH_POWER_2_OR_LESS])],
    ..oracle::SPIDER_MAN_HOMETOWN_HERO
};
