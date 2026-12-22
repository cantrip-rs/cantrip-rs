use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
                cost("{R}{R}"),
                effects::target_creature_gets::<1, -1>,
                "{R}{R}: Target creature gets +1/-1 until end of turn.",
            )
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::FLOWSTONE_OVERSEER
};
