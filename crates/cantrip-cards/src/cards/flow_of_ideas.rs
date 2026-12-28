use cantrip_api::*;
use cantrip_mechanics::{effects, lands};
use cantrip_oracle as oracle;

/// "Draw a card for each Island you control." (CR 121.2, 305.6): any permanent with that land type, basic or not.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::draw_a_card_for_each_of_subtype_you_control::<{ lands::sub(Subtype::Island) }>),
    ..oracle::FLOW_OF_IDEAS
};
