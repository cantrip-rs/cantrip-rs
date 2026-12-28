use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{2}{R}, {T}: Destroy target nonbasic land." (CR 602.2, 701.8).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}{R}").and(TAP), effects::destroy_first_target, "{2}{R}, {T}: Destroy target nonbasic land.")
        .targets(&[targets::NONBASIC_LAND])],
    ..oracle::DWARVEN_MINER
};
