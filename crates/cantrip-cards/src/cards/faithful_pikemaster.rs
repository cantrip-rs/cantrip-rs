use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, scry 2." (CR 603.6a, 701.22a) "As long as it's your turn, this creature has first strike."
/// (CR 611.3a, 702.7).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::itself_during_your_turn,
        statics::have_first_strike,
        "As long as it's your turn, this creature has first strike.",
    )],
    abilities: &[triggered(THIS_ENTERS, effects::scry_two, "When this creature enters, scry 2.")],
    ..oracle::FAITHFUL_PIKEMASTER
};
