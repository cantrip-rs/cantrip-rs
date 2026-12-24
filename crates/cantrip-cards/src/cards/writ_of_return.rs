use cantrip_api::*;
use cantrip_mechanics::{cipher, effects, targets};
use cantrip_oracle as oracle;

/// "Return target creature card from your graveyard to the battlefield tapped. Cipher" (CR 110.2a, 702.99a): the creature is
/// back before the encoding, so the card may be encoded on it.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_first_target_to_battlefield_tapped(g, item)?;
    cipher::encode(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD], effect),
    statics: &[cipher::STATIC],
    delayed: &[cipher::TRIGGER],
    ..oracle::WRIT_OF_RETURN
};
