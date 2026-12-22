use cantrip_api::*;
use cantrip_mechanics::effects::this_gains_flying;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{U}"),
            this_gains_flying,
            "{U}: This creature gains flying until end of turn.",
        ),
    ],
    ..oracle::DUKHARA_PEAFOWL
};
