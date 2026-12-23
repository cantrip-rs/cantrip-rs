use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, effects::discard_a_card, "When this creature enters, discard a card.")],
    ..oracle::PALE_RIDER_OF_TROSTAD
};
