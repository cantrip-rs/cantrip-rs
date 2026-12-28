use cantrip_api::*;
use cantrip_mechanics::{effects, lands};
use cantrip_oracle as oracle;

/// "Draw a card for each Human you control." (CR 121.2, 608.2h)
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::draw_a_card_for_each_of_subtype_you_control::<{ lands::sub(Subtype::Human) }>),
    ..oracle::MASS_APPEAL
};
