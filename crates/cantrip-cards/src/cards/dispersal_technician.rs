use cantrip_api::*;
use cantrip_mechanics::effects::may_return_first_target_to_hand;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "When this creature enters, you may return target artifact to its owner's hand." (CR 603.1, 115.1): the target is
/// chosen as the trigger goes on the stack; the "may" is asked as it resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, may_return_first_target_to_hand, "When this creature enters, you may return target artifact to its owner's hand.")
        .targets(&[targets::ARTIFACT])],
    ..oracle::DISPERSAL_TECHNICIAN
};
