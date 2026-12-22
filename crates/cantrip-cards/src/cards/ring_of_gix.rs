use cantrip_api::*;
use cantrip_mechanics::echo;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        echo!(cost("{3}"), "Echo {3} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)"),
        ability(
                cost("{1}").and(TAP),
                effects::tap_targets,
                "{1}, {T}: Tap target artifact, creature, or land.",
            )
            .targets(&[targets::ARTIFACT_CREATURE_OR_LAND]),
    ],
    ..oracle::RING_OF_GIX
};
