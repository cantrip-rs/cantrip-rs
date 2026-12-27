use cantrip_api::*;
use cantrip_mechanics::{lands, statics, triggers::SQUAD};
use cantrip_oracle as oracle;

/// "Squad {1}{G}" (CR 702.157a) and "Other Elves you control get +1/+1." (CR 613.4c), the anthem of Canopy Tactician's shape.
pub static CARD: CardDef = CardDef {
    kicker: multikicker(mana("{1}{G}")),
    abilities: &[SQUAD],
    statics: &[static_ability(
        Layer::PtModify,
        statics::other_of_subtype_you_control::<{ lands::sub(Subtype::Elf) }>,
        statics::plus_pt::<1, 1>,
        "Other Elves you control get +1/+1.",
    )],
    ..oracle::GALADHRIM_BRIGADE
};
