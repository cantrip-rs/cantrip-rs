use cantrip_api::*;
use cantrip_mechanics::effects::this_gains_flying;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{3}"),
            this_gains_flying,
            "{3}: This creature gains flying until end of turn.",
        ),
    ],
    ..oracle::PATAGIA_GOLEM
};
