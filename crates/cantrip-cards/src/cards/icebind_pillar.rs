use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{S}, {T}"), effects::tap_targets, "{S}, {T}: Tap target artifact or creature. ({S} can be paid with one mana from a snow source.)")
            .targets(&[targets::ARTIFACT_OR_CREATURE]),
    ],
    ..oracle::ICEBIND_PILLAR
};
