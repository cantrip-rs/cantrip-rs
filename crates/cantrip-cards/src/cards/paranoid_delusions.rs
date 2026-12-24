use cantrip_api::*;
use cantrip_mechanics::{cipher, effects, targets};
use cantrip_oracle as oracle;

/// "Target player mills three cards. Cipher" (CR 701.17a, 702.99a): the mill, then the encoding.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_player_mills::<3>(g, item)?;
    cipher::encode(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effect),
    statics: &[cipher::STATIC],
    delayed: &[cipher::TRIGGER],
    ..oracle::PARANOID_DELUSIONS
};
