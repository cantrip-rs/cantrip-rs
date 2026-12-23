use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::YOU_GAIN_LIFE};
use cantrip_oracle as oracle;

/// "Whenever you gain life, this creature gets +1/+1 until end of turn" (CR 603.2, 613.4c, 611.2a): each life gain of its controller,
/// the +1/+1 on this creature until the turn ends. Flying and deathtouch are its printed keywords.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(YOU_GAIN_LIFE, effects::this_gets::<1, 1>, "Whenever you gain life, this creature gets +1/+1 until end of turn.")],
    ..oracle::MALAKIR_FAMILIAR
};
