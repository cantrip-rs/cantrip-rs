//! Populate (CR 701.36): choosing a creature token you control and creating a token that's a copy of it.

use crate::{choose, select, tokens};
use cantrip_api::*;

/// The creature token `item`'s controller chooses to populate (CR 701.36a): nothing if they control none (CR 701.36b), the only one
/// without a question if they control one, and otherwise chosen as the ability resolves, not by targeting (CR 608.2d). `populate` copies
/// it; Ghired, Conclave Exile and Determined Iteration ask for it themselves, their text saying more about how the token is made.
pub fn choose_creature_token(g: &mut dyn Game, item: &StackItem) -> Result<Option<ObjectId>, Suspend> {
    let mut candidates = g.permanents_of(item.controller);
    candidates.retain(|&id| g.obj(id).token && g.chars(id).is(CardType::Creature));
    if candidates.len() <= 1 {
        return Ok(candidates.first().copied());
    }
    let rule = select::Selection::new(select::exactly(1)).called("creature token");
    Ok(choose::select(g, item.controller, item.object, Purpose::Choose, candidates, rule)?.first().copied())
}

/// "Populate" (CR 701.36a): the controller of `item` chooses a creature token they control and creates a token that's a copy of
/// it. Only copiable values are copied: a counter on the chosen token is not (CR 707.2). With no creature token they control,
/// nothing is created (CR 701.36b). Druid's Deliverance, Rootborn Defenses and Wake the Reflections print it.
pub fn populate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(token) = choose_creature_token(g, item)? {
        g.create_token_copies(token, item.controller, 1)?;
    }
    Ok(())
}

/// "Create a 1/1 white Bird creature token with flying, then populate" (CR 111.1, 701.36a): the Bird is made first, so it is one of
/// the creature tokens populate chooses from (CR 608.2c). Eyes in the Skies and Scion of Vitu-Ghazi print it.
pub fn create_a_bird_then_populate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::BIRD, 1)?;
    populate(g, item)
}
