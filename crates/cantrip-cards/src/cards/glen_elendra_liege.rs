use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Other blue creatures you control get +1/+1" and "Other black creatures you control get +1/+1": two abilities, so a
/// creature of both colors gets +2/+2 (the ruling).
pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
            Layer::PtModify,
            statics::other_creatures_of_color_you_control::<{ Color::Blue as u8 }>,
            statics::plus_pt::<1, 1>,
            "Other blue creatures you control get +1/+1.",
        ),
        static_ability(
            Layer::PtModify,
            statics::other_creatures_of_color_you_control::<{ Color::Black as u8 }>,
            statics::plus_pt::<1, 1>,
            "Other black creatures you control get +1/+1.",
        ),
    ],
    ..oracle::GLEN_ELENDRA_LIEGE
};
