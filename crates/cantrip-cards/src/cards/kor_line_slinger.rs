use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::tap_targets, "{T}: Tap target creature with power 3 or less.")
        .targets(&[target(targets::creature_with_power_at_most::<3>)])],
    ..oracle::KOR_LINE_SLINGER
};
