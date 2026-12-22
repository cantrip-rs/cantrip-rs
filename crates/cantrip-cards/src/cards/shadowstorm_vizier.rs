use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        triggered(triggers::YOU_DISCARD, effects::this_gets::<1, 1>, "Whenever you cycle or discard a card, this creature gets +1/+1 until end of turn."),
    ],
    ..oracle::SHADOWSTORM_VIZIER
};
