//! Afterlife (CR 702.135): "Afterlife N" means "When this permanent is put into a graveyard from the battlefield, create N 1/1
//! white and black Spirit creature tokens with flying." Each instance triggers separately (CR 702.135b). Seraph of the Scales
//! prints it; Indebted Spirit prints it and gives it to the creature it enchants.
//!
//! A card with afterlife lists `trigger::<N>(text)` among its `abilities`, or in its `delayed` to grant it
//! (`statics::grant_delayed_ability`), and `tokens::WHITE_BLACK_FLYING_SPIRIT` in its `EXTRA`.

use crate::{tokens, triggers};
use cantrip_api::*;

/// The tokens are the keyword's own, not made by words of the card (`tokens::create_by_rule`): a card whose word "Spirit" was
/// changed still makes Spirits.
fn create_spirits<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_by_rule(g, item.controller, &tokens::WHITE_BLACK_FLYING_SPIRIT, N, false)?;
    Ok(())
}

/// "Afterlife N" (CR 702.135a); `text` is the ability's full text.
pub const fn trigger<const N: u32>(text: &'static str) -> AbilityDef {
    triggered(triggers::THIS_DIES, create_spirits::<N>, text)
}
