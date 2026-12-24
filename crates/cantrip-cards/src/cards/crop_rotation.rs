use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], library::search_for_a_land_onto_the_battlefield),
    // As an additional cost to cast this spell, sacrifice a land.
    additional_cost: Some(Cost::sacrifice(1, cantrip_mechanics::targets::filters::land)),
    ..oracle::CROP_ROTATION
};
