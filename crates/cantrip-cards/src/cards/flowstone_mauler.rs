use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Trample",
    ],
    abilities: &[
        ability(
            cost("{R}"),
            effects::this_gets::<1, -1>,
            "{R}: This creature gets +1/-1 until end of turn.",
        ),
    ],
    ..oracle::FLOWSTONE_MAULER
};
