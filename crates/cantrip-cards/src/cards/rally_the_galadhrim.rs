use cantrip_api::*;
use cantrip_mechanics::{conspire, copy, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL], copy::create_token_copy_of_target),
    optional_cost: Some(conspire::OPTIONAL),
    labels: &["Cast without conspire", "Conspire: tap two untapped creatures you control that share a color with it"],
    abilities: &[conspire::printed("Conspire (As you cast this spell, you may tap two untapped creatures you control that share a color with it. When you do, copy it and you may choose a new target for the copy.)")],
    ..oracle::RALLY_THE_GALADHRIM
};
