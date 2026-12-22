use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, each opponent mills ten cards." (CR 701.17a): every opponent of the controller mills ten, with no
/// target; an opponent with fewer cards than that mills what it has. Flying is on the card's JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, effects::each_opponent_mills::<10>, "When this creature enters, each opponent mills ten cards.")],
    ..oracle::SPHINX_MINDBREAKER
};
