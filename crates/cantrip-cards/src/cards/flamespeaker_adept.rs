use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::YOU_SCRY, effects::this_gets_and_gains_first_strike::<2, 0>, "Whenever you scry, this creature gets +2/+0 and gains first strike until end of turn.")],
    ..oracle::FLAMESPEAKER_ADEPT
};
