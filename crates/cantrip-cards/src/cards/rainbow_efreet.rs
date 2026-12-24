use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{U}{U}: This creature phases out." (CR 702.26b): the shared `this_phases_out`, the ability's source itself.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{U}{U}"), effects::this_phases_out, "{U}{U}: This creature phases out.")],
    ..oracle::RAINBOW_EFREET
};
