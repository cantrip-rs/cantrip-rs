use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target land. You gain 2 life." (CR 701.8a, 119.3, 608.2b)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::LAND], effects::destroy_first_target_and_gain_life::<2>),
    ..oracle::DRAIN_THE_WELL
};
