use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +1/+2 until end of turn." (CR 613.4c, 611.2a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gets::<1, 2>),
    ways: &[flashback::way(cost("{W}"), "Flashback {W}")],
    ..oracle::THRILL_OF_THE_HUNT
};
