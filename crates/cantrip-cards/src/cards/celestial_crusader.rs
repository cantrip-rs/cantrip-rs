use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Other white creatures get +1/+1." (CR 613.4c): every white creature except this one, under either player's control.
fn other_white_creatures(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    affected != source && statics::creatures_of_color::<{ Color::White as u8 }>(q, source, affected, so_far)
}

pub static CARD: CardDef = CardDef {
    // Flash (CR 702.8a) and flying are printed; split second (CR 702.61a) while it is on the stack, the core enforces it.
    keywords: Keywords::of(&[Keyword::Flash, Keyword::Flying, Keyword::SplitSecond]),
    statics: &[static_ability(Layer::PtModify, other_white_creatures, statics::plus_pt::<1, 1>, "Other white creatures get +1/+1.")],
    ..oracle::CELESTIAL_CRUSADER
};
