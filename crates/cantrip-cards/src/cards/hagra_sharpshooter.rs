use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
                cost("{4}{B}"),
                effects::target_creature_gets::<-1, -1>,
                "{4}{B}: Target creature gets -1/-1 until end of turn.",
            )
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::HAGRA_SHARPSHOOTER
};
