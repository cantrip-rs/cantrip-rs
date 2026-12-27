use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Gain control of target creature with mana value X." (CR 115.1, 107.3a, 202.3, 611.2a): a creature whose mana value is exactly X,
/// checked when the target is chosen and again as the spell resolves. Control has no duration, so it lasts.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_WITH_MANA_VALUE_X], effects::gain_control_of_target),
    late_targets: true,
    ..oracle::ENTRANCING_MELODY
};
