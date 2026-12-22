use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Deathtouch",
    ],
    abilities: &[
        triggered(THIS_ENTERS, cantrip_mechanics::effects::become_monarch, "When this creature enters, you become the monarch."),
    ],
    ..oracle::THORN_OF_THE_BLACK_ROSE
};
