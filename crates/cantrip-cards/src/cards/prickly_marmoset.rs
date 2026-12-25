use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::YOU_CYCLE_A_CARD, effects::this_gets::<2, 0>, "Whenever you cycle a card, this creature gets +2/+0 until end of turn.")],
    ..oracle::PRICKLY_MARMOSET
};
