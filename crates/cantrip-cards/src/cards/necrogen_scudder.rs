use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::you_lose_life::<3>, "When this creature enters, you lose 3 life."),
    ],
    ..oracle::NECROGEN_SCUDDER
};
