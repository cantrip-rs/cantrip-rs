use cantrip_api::*;
use cantrip_mechanics::{affinity, effects};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[affinity::for_artifacts],
    abilities: &[ability(cost("{R}"), effects::this_gets::<1, 0>, "{R}: This creature gets +1/+0 until end of turn.")],
    ..oracle::FURNACE_HELLKITE
};
