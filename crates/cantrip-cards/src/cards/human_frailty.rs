use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "Destroy target Human creature." (CR 701.8a, 608.2b)
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(targets::creature_of_subtype::<{ lands::sub(Subtype::Human) }>)], effects::destroy_first_target),
    ..oracle::HUMAN_FRAILTY
};
