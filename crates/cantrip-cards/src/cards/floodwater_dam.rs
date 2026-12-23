use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // X target lands: the slot is counted by the X announced, which the cost charges twice (CR 107.3a, 601.2b-c).
    abilities: &[ability(cost("{X}{X}{1}, {T}"), effects::tap_targets, "{X}{X}{1}, {T}: Tap X target lands.").targets(&[targets::LAND.counted()])],
    ..oracle::FLOODWATER_DAM
};
