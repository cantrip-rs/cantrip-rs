use cantrip_api::*;
use cantrip_mechanics::{effects, metalcraft, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::tap_targets, "Metalcraft \u{2014} {T}: Tap target artifact, creature, or land. Activate only if you control three or more artifacts.")
            .targets(&[targets::ARTIFACT_CREATURE_OR_LAND])
            .condition(metalcraft),
    ],
    ..oracle::VEDALKEN_CERTARCH
};
