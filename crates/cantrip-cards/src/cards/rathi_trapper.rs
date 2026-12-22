use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{B}").and(TAP), effects::tap_targets, "{B}, {T}: Tap target creature.").targets(&[targets::CREATURE]),
    ],
    ..oracle::RATHI_TRAPPER
};
