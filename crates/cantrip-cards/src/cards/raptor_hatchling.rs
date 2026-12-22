use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::THIS_TAKES_DAMAGE};
use cantrip_oracle as oracle;

/// "create a 3/3 green Dinosaur creature token with trample" (CR 111.1): the controller of this creature creates it, through the
/// shared `tokens::create_a_green_dinosaur_trample`. Enrage: CR 207.2c, 603.2c, 510.2, 113.7a.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_TAKES_DAMAGE,
        tokens::create_a_green_dinosaur_trample,
        "Enrage \u{2014} Whenever this creature is dealt damage, create a 3/3 green Dinosaur creature token with trample.",
    )],
    ..oracle::RAPTOR_HATCHLING
};

pub static EXTRA: &[&CardDef] = &[&tokens::GREEN_DINOSAUR_TRAMPLE];
