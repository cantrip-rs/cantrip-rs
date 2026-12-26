use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{1}, {T}: Scry 2." (CR 701.22a, 602.1): the cost is paid as the ability is activated.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}, {T}"), effects::scry_two, "{1}, {T}: Scry 2.")],
    ..oracle::CRYSTAL_BALL
};
