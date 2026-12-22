use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
                cost("{7}{B}"),
                effects::target_creature_gets::<-3, -3>,
                "{7}{B}: Target creature gets -3/-3 until end of turn.",
            )
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::SMOKESPEW_INVOKER
};
