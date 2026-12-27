use cantrip_api::*;
use cantrip_mechanics::{effects, flashback};
use cantrip_oracle as oracle;

/// "Scry 2, then draw a card." (CR 701.22, 121.1): the scry is done in full before the draw. Flashback {4}{U} (CR 702.34).
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::scry_then_draw::<2>),
    ways: &[flashback::way(cost("{4}{U}"), "Flashback {4}{U}")],
    ..oracle::SCOUR_ALL_POSSIBILITIES
};
