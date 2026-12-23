use cantrip_api::*;
use cantrip_mechanics::{effects::this_gains_flying, triggers::YOU_GAIN_LIFE};
use cantrip_oracle as oracle;

/// "Whenever you gain life, this creature gains flying until end of turn" (CR 603.2, 702.9b, 611.2a): each life gain of its
/// controller; the flying lasts until the turn ends.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(YOU_GAIN_LIFE, this_gains_flying, "Whenever you gain life, this creature gains flying until end of turn.")],
    ..oracle::KALASTRIA_NIGHTWATCH
};
