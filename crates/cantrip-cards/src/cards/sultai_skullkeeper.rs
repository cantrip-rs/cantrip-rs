use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, mill two cards." (CR 701.17a): the controller mills two cards, the top two of its library.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, effects::you_mill::<2>, "When this creature enters, mill two cards.")],
    ..oracle::SULTAI_SKULLKEEPER
};
