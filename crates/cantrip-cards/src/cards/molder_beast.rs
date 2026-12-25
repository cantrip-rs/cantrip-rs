use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ARTIFACT_PUT_INTO_A_GRAVEYARD_FROM_THE_BATTLEFIELD,
        effects::this_gets::<2, 0>,
        "Whenever an artifact is put into a graveyard from the battlefield, this creature gets +2/+0 until end of turn.",
    )],
    ..oracle::MOLDER_BEAST
};
