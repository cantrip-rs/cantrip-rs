use cantrip_api::*;
use cantrip_mechanics::effects::this_gains_flying;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{U/R}"),
            this_gains_flying,
            "{U/R}: This creature gains flying until end of turn.",
        ),
    ],
    ..oracle::STREAM_HOPPER
};
