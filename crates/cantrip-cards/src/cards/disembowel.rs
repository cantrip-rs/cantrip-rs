use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature with mana value X." (CR 107.3a, 115.1, 701.8): X is announced before the target is chosen (CR 601.2b-c).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_WITH_MANA_VALUE_X], effects::destroy_first_target),
    late_targets: true,
    ..oracle::DISEMBOWEL
};
