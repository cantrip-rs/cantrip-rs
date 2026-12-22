use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Lifelink",
    ],
    abilities: &[
        ability(
            cost("{2}{B}"),
            effects::this_gets::<1, 1>,
            "{2}{B}: This creature gets +1/+1 until end of turn.",
        ),
    ],
    ..oracle::THIRSTING_SHADE
};
