use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, it deals 5 damage divided as you choose among any number of targets" (CR 601.2d, 603.3d): the
/// targets and their shares are fixed as the trigger goes on the stack, and a target that has become illegal by the time it
/// resolves is taken out with its share (CR 608.2b). Flash and flying are the core's, read from the card's JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::damage_divided_among_targets,
        "When this creature enters, it deals 5 damage divided as you choose among any number of targets.",
    )
    .targets(&[targets::ANY.between(0, TargetSpec::ANY_NUMBER)])
    .divide(Divide { total: 5, reads: None })],
    ..oracle::BOGARDAN_HELLKITE
};
