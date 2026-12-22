use cantrip_api::*;
use cantrip_mechanics::{regenerate, unleash};
use cantrip_oracle as oracle;

/// "{1}{B}: Regenerate this creature." (CR 701.19a). Unleash (CR 702.98): with a +1/+1 counter it can't block.
pub static CARD: CardDef = CardDef {
    enters: Some(unleash::enters),
    statics: &[unleash::CANT_BLOCK],
    abilities: &[ability(cost("{1}{B}"), regenerate::this_effect, "{1}{B}: Regenerate this creature.")],
    ..oracle::GRIM_ROUSTABOUT
};
