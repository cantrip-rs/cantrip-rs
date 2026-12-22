use cantrip_api::*;
use cantrip_mechanics::statics::{have_vigilance, nontoken_creatures_you_control, plus_pt};
use cantrip_oracle as oracle;

/// "Nontoken creatures you control get +1/+1 and have vigilance." Vigilance is given in layer 6 (CR 613.1f) and the +1/+1 in layer
/// 7c (CR 613.4c), by one ability to one set of creatures (CR 613.6).
pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
            Layer::Ability,
            nontoken_creatures_you_control,
            have_vigilance,
            "Nontoken creatures you control get +1/+1 and have vigilance.",
        ),
        static_ability(
            Layer::PtModify,
            nontoken_creatures_you_control,
            plus_pt::<1, 1>,
            "Nontoken creatures you control get +1/+1 and have vigilance.",
        )
        .continues(),
    ],
    ..oracle::ALWAYS_WATCHING
};
