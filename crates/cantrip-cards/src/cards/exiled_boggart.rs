use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_DIES};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_DIES, effects::discard_a_card, "When this creature dies, discard a card.")],
    ..oracle::EXILED_BOGGART
};
