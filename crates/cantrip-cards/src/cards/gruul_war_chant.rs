use cantrip_api::*;
use cantrip_mechanics::statics::{attacking_creatures_you_control, have_menace, plus_pt};
use cantrip_oracle as oracle;

/// "Attacking creatures you control get +1/+0 and have menace." The menace part is a layer 6 static (CR 613.1f, 702.111), the power
/// part a layer 7c static (CR 613.4c). Both are on the attacking creatures its controller controls (CR 109.5), and each
/// applies at any moment (CR 611.3a), for as long as the Chant is on the battlefield (CR 611.3b).
pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
            Layer::Ability,
            attacking_creatures_you_control,
            have_menace,
            "Attacking creatures you control get +1/+0 and have menace.",
        ),
        static_ability(
            Layer::PtModify,
            attacking_creatures_you_control,
            plus_pt::<1, 0>,
            "Attacking creatures you control get +1/+0 and have menace.",
        )
        .continues(),
    ],
    ..oracle::GRUUL_WAR_CHANT
};
