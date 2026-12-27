use cantrip_api::*;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

/// "Other Faerie creatures you control get +1/+1." (CR 613.4c, layer 7c) and "Other Faeries you control have shroud." (CR
/// 613.1f, 702.18a, layer 6). Two static abilities (CR 604.1): the first takes in creatures alone, the second every permanent
/// that is a Faerie (CR 205.3m), a Kindred enchantment among them. Neither takes in the Scion itself.
pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
            Layer::PtModify,
            statics::other_creatures_of_subtype_you_control::<{ lands::sub(Subtype::Faerie) }>,
            statics::plus_pt::<1, 1>,
            "Other Faerie creatures you control get +1/+1.",
        ),
        static_ability(
            Layer::Ability,
            statics::other_of_subtype_you_control::<{ lands::sub(Subtype::Faerie) }>,
            statics::have_shroud,
            "Other Faeries you control have shroud. (They can't be the targets of spells or abilities.)",
        ),
    ],
    ..oracle::SCION_OF_OONA
};
