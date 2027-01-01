use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{2}{G}: This creature gains indestructible until end of turn." (CR 611.2a, 702.12b).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}{G}"), effects::this_gains_indestructible, "{2}{G}: This creature gains indestructible until end of turn.")],
    ..oracle::WILY_BANDAR
};
