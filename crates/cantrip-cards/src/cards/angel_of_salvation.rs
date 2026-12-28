use cantrip_api::*;
use cantrip_mechanics::{prevention, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, prevent the next 5 damage that would be dealt this turn to any number of targets, divided as you
/// choose." (CR 615.7): the targets and their shares, at least 1 each, are fixed as the ability goes on the stack (CR 603.3d,
/// 601.2d); the share of a target that is illegal as it resolves is lost (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        prevention::shield_each_target_its_share,
        "When this creature enters, prevent the next 5 damage that would be dealt this turn to any number of targets, divided as you choose.",
    )
    .targets(&[targets::ANY.between(0, TargetSpec::ANY_NUMBER)])
    .divide(Divide { total: 5, reads: None })],
    granted_preventions: &[prevention::ANY_DAMAGE.text("When this creature enters, prevent the next 5 damage that would be dealt this turn to any number of targets, divided as you choose.")],
    ..oracle::ANGEL_OF_SALVATION
};
