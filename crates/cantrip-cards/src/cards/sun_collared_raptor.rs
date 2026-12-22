use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Trample",
    ],
    abilities: &[
        ability(cost("{2}{R}"), effects::this_gets::<3, 0>, "{2}{R}: This creature gets +3/+0 until end of turn."),
    ],
    ..oracle::SUN_COLLARED_RAPTOR
};
