use cantrip_api::*;
use cantrip_mechanics::statics::{other_creatures_you_control_with_flying, plus_pt};
use cantrip_oracle as oracle;

/// Flying is a core keyword read from its characteristics.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, other_creatures_you_control_with_flying, plus_pt::<1, 1>, "Other creatures you control with flying get +1/+1.")],
    ..oracle::EMPYREAN_EAGLE
};
