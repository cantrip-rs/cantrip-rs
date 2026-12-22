use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // Flash (CR 702.8a) is printed; split second (CR 702.61a) while it is on the stack, the core enforces it.
    keywords: Keywords::of(&[Keyword::Flash, Keyword::SplitSecond]),
    statics: &[static_ability(
        Layer::PtModify,
        statics::creatures_of_color::<{ Color::White as u8 }>,
        statics::plus_pt::<1, -1>,
        "White creatures get +1/-1.",
    )],
    ..oracle::SULFUR_ELEMENTAL
};
