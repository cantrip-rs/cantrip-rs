use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Haste",
    ],
    abilities: &[
        ability(
            cost("{0}"),
            effects::this_gets::<1, -1>,
            "{0}: This creature gets +1/-1 until end of turn.",
        ),
    ],
    ..oracle::FLOWSTONE_HELLION
};
