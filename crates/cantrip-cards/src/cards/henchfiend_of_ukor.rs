use cantrip_api::*;
use cantrip_mechanics::echo;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Haste",
    ],
    abilities: &[
        echo!(cost("{1}{B}"), "Echo {1}{B} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)"),
        ability(
            cost("{B/R}"),
            effects::this_gets::<1, 0>,
            "{B/R}: This creature gets +1/+0 until end of turn.",
        ),
    ],
    ..oracle::HENCHFIEND_OF_UKOR
};
