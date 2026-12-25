use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{W}").and(TAP),
        effects::tap_targets,
        "{1}{W}, {T}: Tap target creature without flying.",
    )
    .targets(&[targets::CREATURE_WITHOUT_FLYING])],
    ..oracle::DROMOKA_DUNECASTER
};
