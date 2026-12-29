use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target land. Its controller loses 2 life." (CR 115.1, 119.3, 701.8, 608.2h): the controller is read just before the land is destroyed.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::LAND], effects::destroy_first_target_and_its_controller_loses::<2>),
    ..oracle::SPREADING_ROT
};
