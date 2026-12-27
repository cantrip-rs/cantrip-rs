use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_DIES, effects::gain_control_of_target, "When Keiga dies, gain control of target creature.")
        .targets(&[targets::CREATURE])],
    ..oracle::KEIGA_THE_TIDE_STAR
};
