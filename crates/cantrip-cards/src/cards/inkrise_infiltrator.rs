use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        ability(cost("{3}{B}"), effects::this_gets::<2, 2>, "{3}{B}: This creature gets +2/+2 until end of turn."),
    ],
    ..oracle::INKRISE_INFILTRATOR
};
