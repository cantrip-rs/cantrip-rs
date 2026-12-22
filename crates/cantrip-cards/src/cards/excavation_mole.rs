use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Trample",
    ],
    abilities: &[
        triggered(THIS_ENTERS, effects::you_mill::<3>, "When this creature enters, mill three cards."),
    ],
    ..oracle::EXCAVATION_MOLE
};
