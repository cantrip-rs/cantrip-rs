use cantrip_api::*;
use cantrip_mechanics::effects::return_first_target_to_hand;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "When this creature enters, return target artifact or enchantment to its owner's hand." (CR 603.1, 115.1): mandatory;
/// only an artifact or an enchantment is a legal target.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, return_first_target_to_hand, "When this creature enters, return target artifact or enchantment to its owner's hand.")
        .targets(&[targets::ARTIFACT_OR_ENCHANTMENT])],
    ..oracle::STERN_PROCTOR
};
