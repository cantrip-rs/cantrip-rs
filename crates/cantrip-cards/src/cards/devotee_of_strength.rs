use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
                cost("{4}{G}"),
                effects::target_creature_gets::<2, 2>,
                "{4}{G}: Target creature gets +2/+2 until end of turn.",
            )
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::DEVOTEE_OF_STRENGTH
};
