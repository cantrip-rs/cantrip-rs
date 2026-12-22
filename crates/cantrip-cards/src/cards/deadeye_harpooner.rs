use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, history, targets};
use cantrip_oracle as oracle;

/// "Revolt — When this creature enters, if a permanent left the battlefield under your control this turn, destroy target tapped
/// creature an opponent controls." (CR 207.2c, 603.4, 701.8a): the target must be tapped as the ability goes on the stack.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::destroy_first_target,
        "Revolt — When this creature enters, if a permanent left the battlefield under your control this turn, destroy target tapped creature an opponent controls.",
    )
    .targets(&[targets::TAPPED_CREATURE_AN_OPPONENT_CONTROLS])
    .condition(history::disappear)],
    ..oracle::DEADEYE_HARPOONER
};
