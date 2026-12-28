use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP.and(SACRIFICE_THIS), effects::destroy_first_target, "{T}, Sacrifice this creature: Destroy target Aura.")
        .targets(&[target(targets::permanent_of_subtype::<{ lands::sub(Subtype::Aura) }>)])],
    ..oracle::HAAZDA_EXONERATOR
};
