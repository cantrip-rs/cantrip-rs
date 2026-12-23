use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::tap_each_creature_opponents_control,
        "Psychic Defense \u{2014} When this creature enters, tap all creatures you don't control.",
    )],
    ..oracle::GITHZERAI_MONK
};
