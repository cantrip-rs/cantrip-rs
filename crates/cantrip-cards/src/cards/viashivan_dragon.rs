use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        ability(
            cost("{R}"),
            effects::this_gets::<1, 0>,
            "{R}: This creature gets +1/+0 until end of turn.",
        ),
        ability(
            cost("{G}"),
            effects::this_gets::<0, 1>,
            "{G}: This creature gets +0/+1 until end of turn.",
        ),
    ],
    ..oracle::VIASHIVAN_DRAGON
};
