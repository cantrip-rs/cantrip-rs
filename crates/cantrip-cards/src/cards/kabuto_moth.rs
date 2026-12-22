use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        ability(TAP, effects::target_creature_gets::<1, 2>, "{T}: Target creature gets +1/+2 until end of turn.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::KABUTO_MOTH
};
