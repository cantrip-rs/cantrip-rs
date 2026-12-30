use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{1}: Target creature with power 5 or greater gains first strike until end of turn." (CR 702.7b, 611.2a): the target is judged on
/// its layered power as the ability is chosen and again as it resolves. The Gargantuan can target itself (it has power 5).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}"),
        effects::first_target_gains_first_strike,
        "{1}: Target creature with power 5 or greater gains first strike until end of turn.",
    )
    .targets(&[targets::CREATURE_WITH_POWER_5_OR_GREATER])],
    ..oracle::RAKECLAW_GARGANTUAN
};
