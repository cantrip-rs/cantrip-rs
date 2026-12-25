use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{R}"),
        effects::this_gets_plus_x_plus_0_for_artifacts_you_control,
        "{1}{R}: This creature gets +X/+0 until end of turn, where X is the number of artifacts you control.",
    )],
    ..oracle::HELLKITE_IGNITER
};
