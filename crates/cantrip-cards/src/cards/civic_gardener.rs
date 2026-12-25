use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, untap target creature or land." (CR 701.26b): an untapped target is untouched.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ATTACKS, effects::untap_targets, "Whenever this creature attacks, untap target creature or land.")
        .targets(&[targets::CREATURE_OR_LAND])],
    ..oracle::CIVIC_GARDENER
};
