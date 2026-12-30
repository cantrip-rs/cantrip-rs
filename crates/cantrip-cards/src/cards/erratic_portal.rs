use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}, {T}"),
        effects::return_target_to_hand_unless_its_controller_pays::<0>,
        "{1}, {T}: Return target creature to its owner's hand unless its controller pays {1}.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::ERRATIC_PORTAL
};
