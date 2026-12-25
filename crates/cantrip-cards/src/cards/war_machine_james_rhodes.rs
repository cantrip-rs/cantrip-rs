use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Whenever War Machine attacks, tap up to one target creature." (CR 701.26a, 115.1): none chosen is allowed; the one chosen is
/// tapped if it is still a legal target as the ability resolves (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ATTACKS, effects::tap_targets, "Whenever War Machine attacks, tap up to one target creature.")
        .targets(&[targets::CREATURE.between(0, 1)])],
    ..oracle::WAR_MACHINE_JAMES_RHODES
};
