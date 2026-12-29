use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, lands};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Dinosaur spells you cast cost {1} less to cast." (CR 601.2f, 118.7a)
    cost_changes: &[cost_reduction::subtype_spells_you_cast::<1, { lands::sub(Subtype::Dinosaur) }>],
    ..oracle::KINJALLIS_CALLER
};
