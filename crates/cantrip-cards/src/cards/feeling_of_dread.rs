use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets};
use cantrip_oracle as oracle;

/// "Tap up to two target creatures." (CR 701.26a, 608.2b): each target still legal as the spell resolves is tapped.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, 2)], effects::tap_targets),
    ways: &[flashback::way(cost("{1}{U}"), "Flashback {1}{U}")],
    ..oracle::FEELING_OF_DREAD
};
