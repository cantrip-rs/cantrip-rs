use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Tap target creature an opponent controls and put three stun counters on it." The counters go on a creature that was already
/// tapped too (the ruling; CR 701.26a, 122.1d).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_AN_OPPONENT_CONTROLS], effects::tap_and_stun::<3>),
    ..oracle::TRANQUILIZE
};
