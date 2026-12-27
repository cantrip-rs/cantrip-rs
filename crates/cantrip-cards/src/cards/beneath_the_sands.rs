use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// Its spell ability has Rampant Growth's exact text.
pub static CARD: CardDef = CardDef {
    spell: super::rampant_growth::CARD.spell,
    abilities: &[triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)")],
    ..oracle::BENEATH_THE_SANDS
};
