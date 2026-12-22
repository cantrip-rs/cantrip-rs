use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Trample",
    ],
    abilities: &[
        ability(cost("{1}{R}"), effects::this_gets::<2, 0>, "{1}{R}: This creature gets +2/+0 until end of turn."),
    ],
    ..oracle::FERAL_RIDGEWOLF
};
