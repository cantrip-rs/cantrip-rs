use cantrip_api::*;
use cantrip_mechanics::{hand, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], hand::first_target_discards_a_card_you_choose),
    ..oracle::COERCION
};
