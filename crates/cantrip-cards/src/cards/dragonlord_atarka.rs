use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When Dragonlord Atarka enters, it deals 5 damage divided as you choose among any number of target creatures and/or planeswalkers
/// your opponents control" (CR 601.2d, 603.3d): the targets and their shares are fixed as the trigger goes on the stack, with one
/// damage at least on each; a target that has become illegal by the time it resolves is taken out with its share (CR 608.2b). With
/// no target the trigger does nothing. Flying and trample are the core's, read from the card's JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::damage_divided_among_targets,
        "When Dragonlord Atarka enters, it deals 5 damage divided as you choose among any number of target creatures and/or planeswalkers your opponents control.",
    )
    .targets(&[targets::CREATURE_OR_PLANESWALKER_AN_OPPONENT_CONTROLS.between(0, TargetSpec::ANY_NUMBER)])
    .divide(Divide { total: 5, reads: None })],
    ..oracle::DRAGONLORD_ATARKA
};
