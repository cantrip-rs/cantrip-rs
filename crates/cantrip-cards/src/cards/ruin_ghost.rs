use cantrip_api::*;
use cantrip_mechanics::{exile_and_return_target_0_under_your_control, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{W}").and(TAP),
        exile_and_return_target_0_under_your_control,
        "{W}, {T}: Exile target land you control, then return it to the battlefield under your control.",
    )
    .targets(&[targets::LAND_YOU_CONTROL])],
    ..oracle::RUIN_GHOST
};
