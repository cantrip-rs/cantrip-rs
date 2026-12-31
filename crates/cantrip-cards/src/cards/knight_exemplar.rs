use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_mechanics::statics::{have_indestructible, other_creatures_of_subtype_you_control, plus_pt};
use cantrip_oracle as oracle;

/// "Other Knight creatures you control get +1/+1 and have indestructible." (CR 613.1f, 613.6): one effect in two layers. The
/// ability part (layer 6) first, then the +1/+1 (layer 7c) over the same creatures, each the Knight the layers have it as.
pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
            Layer::Ability,
            other_creatures_of_subtype_you_control::<{ lands::sub(Subtype::Knight) }>,
            have_indestructible,
            "Other Knight creatures you control get +1/+1 and have indestructible.",
        ),
        static_ability(
            Layer::PtModify,
            other_creatures_of_subtype_you_control::<{ lands::sub(Subtype::Knight) }>,
            plus_pt::<1, 1>,
            "Other Knight creatures you control get +1/+1 and have indestructible.",
        )
        .continues(),
    ],
    ..oracle::KNIGHT_EXEMPLAR
};
