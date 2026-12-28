use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::destroy_first_target_and_its_controller_loses::<2>),
    ..oracle::SIP_OF_HEMLOCK
};
