use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Tap up to two target creatures." (CR 701.26a, 608.2b): the targets are chosen zero, one or two at a time, and each one still
/// a legal target as the spell resolves is tapped together (`effects::tap_targets`). With no target chosen it resolves and does
/// nothing.
pub static DIZZYING_SWOOP: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, 2)], effects::tap_targets),
    ..oracle::DIZZYING_SWOOP
};

/// Flying (CR 702.9) is a keyword from the content JSON, so this creature has no ability of its own. Its Adventure, Dizzying
/// Swoop, is exiled as it resolves (CR 716.3d), and the creature can then be cast from exile.
pub static CARD: CardDef = CardDef {
    adventure: Some(&DIZZYING_SWOOP),
    ..oracle::ARDENVALE_TACTICIAN
};

pub static EXTRA: &[&CardDef] = &[&DIZZYING_SWOOP];
