use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        effects::switch_this_power_and_toughness,
        "Whenever this creature attacks, switch its power and toughness until end of turn.",
    )],
    ..oracle::VALAKUT_FIREBOAR
};
