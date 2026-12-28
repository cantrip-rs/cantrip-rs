use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::{if_you_cast_it, THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::destroy_all_creatures_not_of_type::<{ CardType::Artifact as u8 }>,
        "When this creature enters, if you cast it, destroy all nonartifact creatures.",
    )
    .condition(if_you_cast_it)],
    ..oracle::CRYSTALLINE_ENTITY
};
