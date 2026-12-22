use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        ability(cost("{T}"), effects::first_target_gains_flying, "{T}: Target creature gains flying until end of turn.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::WIND_DANCER
};
