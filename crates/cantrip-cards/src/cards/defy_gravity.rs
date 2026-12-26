use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets};
use cantrip_oracle as oracle;

/// "Target creature gains flying until end of turn." (CR 702.9b, 611.2a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::first_target_gains_flying),
    ways: &[flashback::way(cost("{U}"), "Flashback {U}")],
    ..oracle::DEFY_GRAVITY
};
