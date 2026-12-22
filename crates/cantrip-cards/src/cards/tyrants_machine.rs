use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{4}").and(TAP), effects::tap_targets, "{4}, {T}: Tap target creature.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::TYRANTS_MACHINE
};
