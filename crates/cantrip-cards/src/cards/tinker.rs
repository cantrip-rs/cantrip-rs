use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], library::search_for_an_artifact_onto_the_battlefield),
    // As an additional cost to cast this spell, sacrifice an artifact (CR 118.8).
    additional_cost: Some(Cost::sacrifice(1, targets::filters::artifact)),
    ..oracle::TINKER
};
