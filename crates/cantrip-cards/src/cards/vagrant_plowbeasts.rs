use cantrip_api::*;
use cantrip_mechanics::{regenerate, targets};
use cantrip_oracle as oracle;

/// "{1}: Regenerate target creature with power 5 or greater." (CR 701.19a).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}"),
        regenerate::target_effect,
        "{1}: Regenerate target creature with power 5 or greater.",
    )
    .targets(&[targets::CREATURE_WITH_POWER_5_OR_GREATER])],
    ..oracle::VAGRANT_PLOWBEASTS
};
