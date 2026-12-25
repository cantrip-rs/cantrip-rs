use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::untap_all_creatures_you_control,
        "When this creature enters, untap all creatures you control.",
    )],
    ..oracle::VILLAGE_BELL_RINGER
};
