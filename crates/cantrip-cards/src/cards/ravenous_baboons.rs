use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, destroy target nonbasic land." (CR 603.2, 701.8, 205.4): a basic land (CR 205.4a) is not a legal
/// target; any other land, whoever controls it, is.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, effects::destroy_first_target, "When this creature enters, destroy target nonbasic land.")
        .targets(&[targets::NONBASIC_LAND])],
    ..oracle::RAVENOUS_BABOONS
};
