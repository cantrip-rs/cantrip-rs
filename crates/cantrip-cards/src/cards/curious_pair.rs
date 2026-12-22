use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// The Adventure, Treats to Share: "Create a Food token." (CR 716)
pub static TREATS_TO_SHARE_CARD: CardDef = CardDef {
    spell: spell(&[], tokens::create_a_food_token),
    ..oracle::TREATS_TO_SHARE
};

pub static CARD: CardDef = CardDef {
    adventure: Some(&TREATS_TO_SHARE_CARD),
    ..oracle::CURIOUS_PAIR
};

pub static EXTRA: &[&CardDef] = &[&TREATS_TO_SHARE_CARD, &tokens::FOOD];
