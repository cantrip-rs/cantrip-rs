use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever Kilo becomes tapped, proliferate." (CR 603.2e, 701.34a): once each time it goes from untapped to tapped,
/// whether by attacking (CR 508.1f), for a cost or by an effect.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_BECOMES_TAPPED, effects::proliferate, "Whenever Kilo becomes tapped, proliferate.")],
    ..oracle::KILO_APOGEE_MIND
};
