use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::A_SOURCE_DEALS_DAMAGE_TO_THIS,
        effects::subjects_controller_gains_control_of_this,
        "Whenever a source deals damage to this creature, that source's controller gains control of this creature.",
    )],
    ..oracle::CRAG_SAURIAN
};
