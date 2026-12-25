use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{3}{W}"), effects::tap_targets, "{3}{W}: Tap target creature.").targets(&[targets::CREATURE]),
        ability(cost("{3}{W}"), effects::this_gets::<0, 5>, "{3}{W}: This creature gets +0/+5 until end of turn."),
    ],
    ..oracle::CROWD_FAVORITES
};
