use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{R}"), effects::target_creature_gets::<1, 0>, "{R}: Target creature gets +1/+0 until end of turn.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::CAPTIVE_FLAME
};
