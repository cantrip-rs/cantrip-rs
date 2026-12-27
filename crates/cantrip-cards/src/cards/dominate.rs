use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Gain control of target creature with mana value X or less." (CR 115.1, 107.3a, 202.3, 611.2a): a creature whose mana value is X at
/// most, checked when the target is chosen and again as the spell resolves; control has no duration, so it lasts.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_WITH_MANA_VALUE_X_OR_LESS], effects::gain_control_of_target),
    late_targets: true,
    ..oracle::DOMINATE
};
