//! Gravestorm (CR 702.69a): "When you cast this spell, copy it for each permanent that was put into a graveyard from the
//! battlefield this turn. If the spell has any targets, you may choose new targets for any of the copies." Bitter Ordeal, Follow
//! the Bodies and Ominous Harvest print it.
//!
//! A card with gravestorm lists `trigger(text)` among its `abilities`. It triggers from the stack when the spell is cast. Unlike
//! storm's "cast before it" (CR 702.40a), nothing fixes the number to the cast: it is counted as the ability resolves (CR
//! 608.2h), so a permanent that dies in response counts.

use crate::history::permanents_put_into_a_graveyard_this_turn;
use cantrip_api::*;

/// Copies the spell once for each of those permanents, each copy offered new targets (CR 707.10, 707.10c), whether or not the spell
/// is still on the stack (CR 608.2h). The number is counted once, before the first copy is made.
fn copy_per_permanent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let times = permanents_put_into_a_graveyard_this_turn(g) as u32;
    g.copy_spell_times(item.object, item.controller, true, times)?;
    Ok(())
}

/// The gravestorm ability itself; `text` is the card's own reminder text.
pub const fn trigger(text: &'static str) -> AbilityDef {
    triggered(crate::triggers::CAST_THIS_SPELL, copy_per_permanent, text)
}
