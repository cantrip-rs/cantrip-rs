use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_mechanics::statics::{have_vigilance, your_creatures};
use cantrip_oracle as oracle;

/// "Creatures you control get +0/+1 for each Gate you control and have vigilance." One ability in two layers (CR 613.6): vigilance
/// in layer 6 (CR 613.1f), whatever the number of Gates, and the toughness in layer 7c (CR 613.4c), counted as the earlier layers
/// left the Gates.
pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
            Layer::Ability,
            your_creatures,
            have_vigilance,
            "Creatures you control get +0/+1 for each Gate you control and have vigilance.",
        ),
        static_ability(
            Layer::PtModify,
            your_creatures,
            lands::plus_per_subtype_you_control::<{ lands::sub(Subtype::Gate) }, false, 0, 1>,
            "Creatures you control get +0/+1 for each Gate you control and have vigilance.",
        )
        .continues(),
    ],
    ..oracle::HOLD_THE_GATES
};
