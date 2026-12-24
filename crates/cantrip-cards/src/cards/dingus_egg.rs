use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::LAND_PUT_INTO_A_GRAVEYARD_FROM_THE_BATTLEFIELD,
            effects::ping_subject_controller::<2>,
            "Whenever a land is put into a graveyard from the battlefield, this artifact deals 2 damage to that land's controller.",
        ),
    ],
    ..oracle::DINGUS_EGG
};
