use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(targets::creature_not_of_subtype::<{ lands::sub(Subtype::Merfolk) }>)], effects::destroy_first_target),
    ..oracle::WALK_THE_PLANK
};
