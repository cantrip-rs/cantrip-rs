use cantrip_api::*;
use cantrip_mechanics::{effects, history, lands, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::destroy_all_creatures_not_of_subtype::<{ lands::sub(Subtype::Dinosaur) }>,
        "When this creature enters, if you cast it from your hand, destroy all non-Dinosaur creatures.",
    )
    .condition(history::if_you_cast_it_from_your_hand)],
    ..oracle::WAKENING_SUNS_AVATAR
};
