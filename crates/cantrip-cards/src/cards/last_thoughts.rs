use cantrip_api::*;
use cantrip_mechanics::{cipher, effects};
use cantrip_oracle as oracle;

/// "Draw a card. Cipher" (CR 121.1, 702.99a): the draw, then the encoding.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)?;
    cipher::encode(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    statics: &[cipher::STATIC],
    delayed: &[cipher::TRIGGER],
    ..oracle::LAST_THOUGHTS
};
