use cantrip_api::*;
use cantrip_mechanics::{cipher, effects, targets};
use cantrip_oracle as oracle;

/// "Target opponent loses 3 life. Cipher" (CR 119.3, 702.99a): the loss, then the encoding.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_player_loses_life::<3>(g, item)?;
    cipher::encode(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], effect),
    statics: &[cipher::STATIC],
    delayed: &[cipher::TRIGGER],
    ..oracle::SHADOW_SLICE
};
