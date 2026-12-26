use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets};
use cantrip_oracle as oracle;

/// "Return target permanent to its owner's hand." (CR 400.3, 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PERMANENT], effects::return_first_target_to_hand),
    ways: &[flashback::way(cost("{5}{U}{U}"), "Flashback {5}{U}{U}")],
    ..oracle::DEMATERIALIZE
};
