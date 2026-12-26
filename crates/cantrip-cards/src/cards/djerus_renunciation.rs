use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// Tap up to two target creatures. (CR 701.26a, 115.1)
pub static CARD: CardDef = CardDef {
    abilities: &[triggers::cycling(mana("{W}"), "Cycling {W} ({W}, Discard this card: Draw a card.)")],
    spell: spell(&[targets::CREATURE.between(0, 2)], effects::tap_targets),
    ..oracle::DJERUS_RENUNCIATION
};
