use cantrip_api::*;
use cantrip_mechanics::{affinity, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[affinity::for_artifacts],
    abilities: &[
        ability(TAP, effects::target_creature_gets::<1, 0>, "{T}: Target creature gets +1/+0 until end of turn.").targets(&[targets::CREATURE]),
    ],
    ..oracle::TOOTH_OF_CHISS_GORIA
};
