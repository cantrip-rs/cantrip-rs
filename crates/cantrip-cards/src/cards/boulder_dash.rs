use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Boulder Dash deals 2 damage to any target and 1 damage to any other target." (CR 120.3, 608.2b): both are dealt together
/// by the spell, each target still legal as it resolves taking its own amount.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY, targets::ANY_TARGET_OTHER_THAN_THOSE_CHOSEN], effects::damage_first_two_targets::<2, 1>),
    ..oracle::BOULDER_DASH
};
