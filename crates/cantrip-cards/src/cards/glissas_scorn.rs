use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT], effects::destroy_first_target_and_its_controller_loses::<1>),
    ..oracle::GLISSAS_SCORN
};
