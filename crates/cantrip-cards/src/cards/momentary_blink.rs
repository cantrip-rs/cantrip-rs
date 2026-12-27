use cantrip_api::*;
use cantrip_mechanics::{flashback, targets};
use cantrip_oracle as oracle;

/// "Exile target creature you control, then return it to the battlefield under its owner's control." It returns as a
/// new object (CR 400.7); a token exiled this way ceases to exist and does not return (CR 111.7). Nothing happens if
/// the creature is no longer a legal target (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL], cantrip_mechanics::exile_and_return_target_0),
    ways: &[flashback::way(cost("{3}{U}"), "Flashback {3}{U}")],
    ..oracle::MOMENTARY_BLINK
};
