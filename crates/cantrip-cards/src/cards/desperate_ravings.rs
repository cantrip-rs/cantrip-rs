use cantrip_api::*;
use cantrip_mechanics::{effects, flashback};
use cantrip_oracle as oracle;

/// "Draw two cards, then discard a card at random." (CR 121.1, 701.9b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::draw_then_discard_at_random::<2, 1>),
    ways: &[flashback::way(cost("{2}{U}"), "Flashback {2}{U}")],
    ..oracle::DESPERATE_RAVINGS
};
