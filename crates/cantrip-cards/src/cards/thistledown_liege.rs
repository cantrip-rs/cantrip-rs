use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// Flash is a core keyword. Two separate abilities, so a creature that is both white and blue gets +2/+2 (the card's ruling).
pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
            Layer::PtModify,
            statics::other_creatures_of_color_you_control::<{ Color::White as u8 }>,
            statics::plus_pt::<1, 1>,
            "Other white creatures you control get +1/+1.",
        ),
        static_ability(
            Layer::PtModify,
            statics::other_creatures_of_color_you_control::<{ Color::Blue as u8 }>,
            statics::plus_pt::<1, 1>,
            "Other blue creatures you control get +1/+1.",
        ),
    ],
    ..oracle::THISTLEDOWN_LIEGE
};
