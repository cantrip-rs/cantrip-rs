use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}").and(TAP), effects::tap_targets, "{2}, {T}: Tap target creature.").targets(&[targets::CREATURE]),
    ],
    ..oracle::GAVONY_TRAPPER
};
