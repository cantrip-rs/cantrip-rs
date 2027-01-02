use cantrip_api::*;
use cantrip_mechanics::statics::{have_vigilance, other_creatures_you_control};
use cantrip_oracle as oracle;

/// Flying and vigilance are core keywords. "Other creatures you control have vigilance." (CR 613.1f, layer 6)
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, other_creatures_you_control, have_vigilance, "Other creatures you control have vigilance.")],
    ..oracle::AANG_AIR_NOMAD
};
