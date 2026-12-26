use cantrip_api::*;
use cantrip_mechanics::{effects, lands, morph, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[morph::way(
        Cost::return_to_hand(2, targets::filters::land_type::<{ lands::sub(Subtype::Island) }>),
        "Morph\u{2014}Return two Islands you control to their owner's hand.",
    )],
    abilities: &[triggered(triggers::THIS_TURNED_FACE_UP, |g, item| effects::draw(g, item, 2), "When this creature is turned face up, draw two cards.")],
    ..oracle::FATHOM_SEER
};
