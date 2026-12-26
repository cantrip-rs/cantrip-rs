use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{1}, {T}: Scry 1." (CR 701.22a, 602.1). Indestructible is printed on the card (CR 702.12b).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}, {T}"), effects::scry_one, "{1}, {T}: Scry 1.")],
    ..oracle::DARKSTEEL_PENDANT
};
