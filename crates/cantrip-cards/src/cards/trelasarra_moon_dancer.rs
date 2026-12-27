use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::YOU_GAIN_LIFE, effects::plus_one_counter_on_this_and_scry::<1>, "Whenever you gain life, put a +1/+1 counter on Trelasarra and scry 1.")],
    ..oracle::TRELASARRA_MOON_DANCER
};
