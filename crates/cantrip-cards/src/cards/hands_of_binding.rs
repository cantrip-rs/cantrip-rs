use cantrip_api::*;
use cantrip_mechanics::{cipher, effects, targets};
use cantrip_oracle as oracle;

/// "Tap target creature an opponent controls. That creature doesn't untap during its controller's next untap step. Cipher"
/// (CR 701.26a, 502.3, 702.99a): the shared tap-and-keep-tapped, then the encoding.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::tap_and_keep_tapped(g, item)?;
    cipher::encode(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_AN_OPPONENT_CONTROLS], effect),
    statics: &[cipher::STATIC],
    delayed: &[cipher::TRIGGER],
    ..oracle::HANDS_OF_BINDING
};
