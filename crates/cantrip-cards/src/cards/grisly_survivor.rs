use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOU_DISCARD, effects::this_gets::<2, 0>, "Whenever you cycle or discard a card, this creature gets +2/+0 until end of turn."),
    ],
    ..oracle::GRISLY_SURVIVOR
};
