use cantrip_api::*;
use cantrip_mechanics::statics::{colored_creatures_you_control, have_wither};
use cantrip_oracle as oracle;

/// "Black creatures you control have wither." (CR 702.80, 613.1f)
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        colored_creatures_you_control::<{ Color::Black as u8 }>,
        have_wither,
        "Black creatures you control have wither.",
    )],
    ..oracle::CORROSIVE_MENTOR
};
