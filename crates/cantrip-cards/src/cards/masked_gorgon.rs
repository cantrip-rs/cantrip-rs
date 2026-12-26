use cantrip_api::*;
use cantrip_mechanics::statics::{creatures_of_color, itself_with_threshold};
use cantrip_mechanics::{lands, protection};
use cantrip_oracle as oracle;

const GREEN: u8 = Color::Green as u8;
const WHITE: u8 = Color::White as u8;

/// "Green creatures and white creatures": every creature that is either color, whoever controls it, once if it is both.
fn green_creatures_and_white_creatures(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    creatures_of_color::<GREEN>(q, source, affected, so_far) || creatures_of_color::<WHITE>(q, source, affected, so_far)
}

/// "Has protection from green and from white" (CR 702.16a).
fn protection_from_green_and_from_white(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    protection::from_color::<GREEN>(q, source, chars);
    protection::from_color::<WHITE>(q, source, chars);
}

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
            Layer::Ability,
            green_creatures_and_white_creatures,
            protection::from_subtype_apply::<{ lands::sub(Subtype::Gorgon) }>,
            "Green creatures and white creatures have protection from Gorgons.",
        ),
        static_ability(
            Layer::Ability,
            itself_with_threshold,
            protection_from_green_and_from_white,
            "Threshold \u{2014} This creature has protection from green and from white as long as there are seven or more cards in your graveyard.",
        ),
    ],
    ..oracle::MASKED_GORGON
};
