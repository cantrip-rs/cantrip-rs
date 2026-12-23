use cantrip_api::*;
use cantrip_mechanics::{protection, statics};
use cantrip_oracle as oracle;

/// "White creatures you control" (CR 105.2, 109.2) for the first static: a creature you control that is white.
fn white_creatures_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::your_creatures(q, source, affected, so_far) && statics::creatures_of_color::<{ Color::White as u8 }>(q, source, affected, so_far)
}

/// "Black creatures you control" (CR 105.2, 109.2) for the second static: a creature you control that is black.
fn black_creatures_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::your_creatures(q, source, affected, so_far) && statics::creatures_of_color::<{ Color::Black as u8 }>(q, source, affected, so_far)
}

/// "White creatures you control have protection from black. Black creatures you control have protection from white." (CR 702.16a,
/// layer 6): each creature you control gets the protection for its own colour, and a white-and-black creature gets both.
pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
            Layer::Ability,
            white_creatures_you_control,
            protection::from_color::<{ Color::Black as u8 }>,
            "White creatures you control have protection from black.",
        ),
        static_ability(
            Layer::Ability,
            black_creatures_you_control,
            protection::from_color::<{ Color::White as u8 }>,
            "Black creatures you control have protection from white.",
        ),
    ],
    ..oracle::RIGHTEOUS_WAR
};
