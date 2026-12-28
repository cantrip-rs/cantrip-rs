use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "Destroy target non-Elf creature." (CR 701.8a, 608.2b)
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(targets::creature_not_of_subtype::<{ lands::sub(Subtype::Elf) }>)], effects::destroy_first_target),
    ..oracle::EYEBLIGHTS_ENDING
};
