use cantrip_api::*;
use cantrip_mechanics::{cipher, effects, targets};
use cantrip_oracle as oracle;

/// "Return target creature card from your graveyard to your hand. Cipher" (CR 702.99a): the return, then the encoding.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_first_target_to_hand(g, item)?;
    cipher::encode(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD], effect),
    statics: &[cipher::STATIC],
    delayed: &[cipher::TRIGGER],
    ..oracle::MIDNIGHT_RECOVERY
};
