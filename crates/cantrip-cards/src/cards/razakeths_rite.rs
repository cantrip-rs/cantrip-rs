use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Search your library for a card, put that card into your hand, then shuffle" (CR 701.23d, 701.23e, 701.24a): identical to
/// Demonic Tutor, so it is that card's spell. Cycling {B} (CR 702.29a) is its own ability.
pub static CARD: CardDef = CardDef {
    spell: super::demonic_tutor::CARD.spell,
    abilities: &[triggers::cycling(mana("{B}"), "Cycling {B} ({B}, Discard this card: Draw a card.)")],
    ..oracle::RAZAKETHS_RITE
};
