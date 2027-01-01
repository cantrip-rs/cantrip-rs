use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Other Scarecrow creatures you control get +1/+1." (CR 613.4c) "Whenever another Scarecrow you control enters, destroy
/// target permanent." (CR 603.6a, 701.8a)
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::other_creatures_of_subtype_you_control::<{ lands::sub(Subtype::Scarecrow) }>,
        statics::plus_pt::<1, 1>,
        "Other Scarecrow creatures you control get +1/+1.",
    )],
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Scarecrow) }>),
        effects::destroy_first_target,
        "Whenever another Scarecrow you control enters, destroy target permanent.",
    )
    .targets(&[targets::PERMANENT])],
    ..oracle::REAPER_KING
};
