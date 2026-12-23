use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, you gain 2 life for each other creature you control." (CR 119.3): `effects::gain_life_per_other_creature_you_control`.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::gain_life_per_other_creature_you_control::<2>,
        "When this creature enters, you gain 2 life for each other creature you control.",
    )],
    ..oracle::GOLDNIGHT_REDEEMER
};
