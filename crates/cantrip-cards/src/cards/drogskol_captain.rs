use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_mechanics::statics::{have_hexproof, other_creatures_of_subtype_you_control, plus_pt};
use cantrip_oracle as oracle;

/// "Other Spirit creatures you control get +1/+1 and have hexproof." (CR 613.1f, 702.11): the hexproof grant in layer 6 and the
/// +1/+1 in layer 7c, both over the other Spirit creatures you control, this creature excluded.
pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
            Layer::Ability,
            other_creatures_of_subtype_you_control::<{ lands::sub(Subtype::Spirit) }>,
            have_hexproof,
            "Other Spirit creatures you control get +1/+1 and have hexproof.",
        ),
        static_ability(
            Layer::PtModify,
            other_creatures_of_subtype_you_control::<{ lands::sub(Subtype::Spirit) }>,
            plus_pt::<1, 1>,
            "Other Spirit creatures you control get +1/+1 and have hexproof.",
        )
        .continues(),
    ],
    ..oracle::DROGSKOL_CAPTAIN
};
