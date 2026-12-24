use cantrip_api::*;
use cantrip_mechanics::{cipher, copy, targets};
use cantrip_oracle as oracle;

/// "Create a token that's a copy of target artifact or creature. Cipher" (CR 707.2, 702.99a): the token is there before the
/// encoding, so the card may be encoded on it.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    copy::create_token_copy_of_target(g, item)?;
    cipher::encode(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_OR_CREATURE], effect),
    statics: &[cipher::STATIC],
    delayed: &[cipher::TRIGGER],
    ..oracle::STOLEN_IDENTITY
};
