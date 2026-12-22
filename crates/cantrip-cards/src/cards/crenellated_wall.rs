use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::target_creature_gets::<0, 4>, "{T}: Target creature gets +0/+4 until end of turn.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::CRENELLATED_WALL
};
