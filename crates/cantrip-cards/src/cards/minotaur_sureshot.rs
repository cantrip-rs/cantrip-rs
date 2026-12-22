use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Reach (This creature can block creatures with flying.)",
    ],
    abilities: &[
        ability(cost("{1}{R}"), effects::this_gets::<1, 0>, "{1}{R}: This creature gets +1/+0 until end of turn."),
    ],
    ..oracle::MINOTAUR_SURESHOT
};
