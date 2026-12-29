use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, you may destroy target artifact." (CR 603.2, 603.5, 701.8): the choice to destroy is made as the
/// trigger resolves, and it does nothing if the artifact is no longer a legal target (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, effects::may_destroy_first_target, "When this creature enters, you may destroy target artifact.")
        .targets(&[targets::ARTIFACT])],
    ..oracle::WILD_CELEBRANTS
};
