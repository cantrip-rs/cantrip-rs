use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{1}: Target creature with power 5 or greater gains indestructible until end of turn." (CR 702.12b, 611.2a): the target is
/// judged on its layered power as the ability is chosen and again as it resolves. Indestructible is printed on the Behemoth too.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}"),
        effects::target_creature_gains_indestructible,
        "{1}: Target creature with power 5 or greater gains indestructible until end of turn.",
    )
    .targets(&[targets::CREATURE_WITH_POWER_5_OR_GREATER])],
    ..oracle::SPEARBREAKER_BEHEMOTH
};
