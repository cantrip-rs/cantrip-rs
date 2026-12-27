use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Gain control of X target creatures and/or planeswalkers." (CR 115.1, 601.2b-c, 611.2a, 613.1b): X targets, each a creature or
/// planeswalker on the battlefield, as many as the X announced as the spell is cast (CR 601.2b). Every target still legal is taken
/// for good as the spell resolves (CR 608.2b); the control has no duration.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_OR_PLANESWALKER.counted()], effects::gain_control_of_targets_for_good),
    ..oracle::MASS_MANIPULATION
};
