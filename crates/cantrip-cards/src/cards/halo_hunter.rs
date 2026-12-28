use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, effects::destroy_first_target, "When this creature enters, destroy target Angel.")
        .targets(&[target(targets::permanent_of_subtype::<{ lands::sub(Subtype::Angel) }>)])],
    ..oracle::HALO_HUNTER
};
