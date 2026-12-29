use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{2}{B}{R}: Destroy target creature that was dealt damage this turn." (CR 602.2, 701.8a): an activated ability whose target is a
/// creature damaged earlier this turn, read from this turn's history.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}{B}{R}"), effects::destroy_first_target, "{2}{B}{R}: Destroy target creature that was dealt damage this turn.")
        .targets(&[targets::CREATURE_THAT_WAS_DEALT_DAMAGE_THIS_TURN])],
    ..oracle::OGRE_SIEGEBREAKER
};
