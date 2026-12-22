use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{T}: Untap target snow land." Any snow land, of either player (CR 115.1, 205.4g): `targets::SNOW_LAND`.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::untap_targets, "{T}: Untap target snow land.").targets(&[targets::SNOW_LAND])],
    ..oracle::SCULPTOR_OF_WINTER
};
