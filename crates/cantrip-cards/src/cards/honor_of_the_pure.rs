use cantrip_api::*;
use cantrip_mechanics::statics::{creatures_of_color, plus_pt, your_creatures};
use cantrip_oracle as oracle;

/// "White creatures you control get +1/+1." A static ability (CR 604.1) that modifies power and toughness in layer 7c (CR 613.4c).
/// A creature is white as the earlier layers left it (CR 613.1e, CR 105.2), and it must be under its controller's control (CR 109.5).
/// It applies at any moment (CR 611.3a), so a creature that becomes white gets the bonus, and one that stops being white loses it.
fn white_creatures_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    your_creatures(q, source, affected, so_far) && creatures_of_color::<{ Color::White as u8 }>(q, source, affected, so_far)
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, white_creatures_you_control, plus_pt::<1, 1>, "White creatures you control get +1/+1.")],
    ..oracle::HONOR_OF_THE_PURE
};
