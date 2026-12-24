//! Convert (CR 701.28): "Convert [this permanent]" turns a double-faced permanent over so that its other face is up, by the
//! rules for transforming (CR 701.28b). It is not transforming: `Game::convert` reports `Event::Converted`.
//!
//! Every function here is about the source of the resolving ability, which converts only if it is still the permanent the
//! ability came from (CR 400.7) and has neither converted nor transformed since the ability was put on the stack or, for a
//! delayed ability, created (CR 701.28f; the core judges it, `Game::convert`).

use crate::effects::{self, ask_may};
use cantrip_api::*;

const ASK: Question = Question::new("Convert", "convert it?", "", "Convert", "Don't convert");

/// "Convert this [permanent]" (CR 701.28a). Blitzwing, Starscream, Ratchet and most other Transformers print it.
pub fn convert_self(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.convert(item.object)?;
    Ok(())
}

/// "[You] draw a card and convert this [permanent]" (CR 608.2c). Goldbug, Scrappy Scout and Prowl, Stoic Strategist print it.
pub fn draw_a_card_and_convert_self(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)?;
    convert_self(g, item)
}

/// "You may convert this [permanent]. If/When you do, ...": whether it was converted, for what follows (CR 608.2c, 603.12).
/// Nothing is asked of a permanent that has left the battlefield, which can't be converted (CR 608.2d). Megatron, Tyrant and
/// Ratchet, Field Medic print it.
pub fn may_convert_self(g: &mut dyn Game, item: &StackItem) -> Result<bool, Suspend> {
    if !g.is_on_battlefield(item.object) || !ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        return Ok(false);
    }
    g.convert(item.object)
}
