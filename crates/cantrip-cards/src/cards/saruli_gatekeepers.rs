use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::gain_life_amount::<7>,
        "When this creature enters, if you control two or more Gates, you gain 7 life.",
    )
    .condition(triggers::you_control_two_or_more::<{ lands::sub(Subtype::Gate) }>)],
    ..oracle::SARULI_GATEKEEPERS
};
