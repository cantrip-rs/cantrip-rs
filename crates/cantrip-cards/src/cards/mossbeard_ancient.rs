use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Trample",
    ],
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            |g, item| effects::gain_life(g, item, 5),
            "When this creature enters, you gain 5 life.",
        ),
    ],
    ..oracle::MOSSBEARD_ANCIENT
};
