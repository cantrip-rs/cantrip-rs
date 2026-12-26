use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::LANDFALL};
use cantrip_oracle as oracle;

/// "Tap target creature an opponent controls." (CR 701.26a, 115.1): the target is chosen as the trigger goes on the stack.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        LANDFALL,
        effects::tap_targets,
        "Landfall \u{2014} Whenever a land you control enters, tap target creature an opponent controls.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::MAKINDI_OX
};
