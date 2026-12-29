use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{T}: Destroy target creature. It can't be regenerated." (CR 602.2, 701.8a, 701.19c); flying is printed in the oracle.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::destroy_first_target_no_regen, "{T}: Destroy target creature. It can't be regenerated.")
        .targets(&[targets::CREATURE])],
    ..oracle::VISARA_THE_DREADFUL
};
