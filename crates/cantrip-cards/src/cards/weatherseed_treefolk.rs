use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_DIES};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_DIES, effects::return_what_it_became_to_hand, "When this creature dies, return it to its owner's hand.")],
    ..oracle::WEATHERSEED_TREEFOLK
};
