use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Trample",
    ],
    abilities: &[
        ability(cost("{3}{G}"), effects::this_gets::<3, 3>, "{3}{G}: This creature gets +3/+3 until end of turn."),
    ],
    ..oracle::ALMIGHTY_BRUSHWAGG
};
