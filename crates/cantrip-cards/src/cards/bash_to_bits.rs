use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets};
use cantrip_oracle as oracle;

/// "Destroy target artifact." (CR 701.8a, 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT], effects::destroy_first_target),
    ways: &[flashback::way(cost("{4}{R}{R}"), "Flashback {4}{R}{R}")],
    ..oracle::BASH_TO_BITS
};
