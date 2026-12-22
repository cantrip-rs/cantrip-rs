use cantrip_api::*;
use cantrip_mechanics::echo;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        echo!(cost("{2}{R}{R}"), "Echo {2}{R}{R} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)"),
        ability(cost("{R}"), effects::this_gets::<1, 0>, "{R}: This creature gets +1/+0 until end of turn."),
    ],
    ..oracle::LIGHTNING_DRAGON
};
