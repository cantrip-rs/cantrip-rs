use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        ability(cost("{3}{W}").and(TAP), effects::tap_targets, "{3}{W}, {T}: Tap target creature.").targets(&[targets::CREATURE]),
    ],
    ..oracle::MOTHRIDER_PATROL
};
