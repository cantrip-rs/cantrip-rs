//! Sweep (an ability word, CR 207.2c, on Arcane spells): "Sweep — Return any number of [Plains] you control to their owner's
//! hand." The lands are chosen as the spell resolves, not targeted (CR 608.2d). Charge Across the Araba, Plow Through Reito,
//! Sink into Takenuma and Barrel Down Sokenzan print it.

use crate::{choose, select};
use cantrip_api::*;

/// "Return any number of [land type] you control to their owner's hand" (CR 608.2d, 400.7): the player chooses none, some or
/// all of the permanents they control with the land type `subtype` (CR 205.3i, 305.6), as the spell resolves. It is the type that
/// counts, not the name, so a dual land with it may be chosen. The lands chosen return together, and how many did is what the
/// card's next sentence counts (`kind` words the choice, as "Plains").
pub fn return_any_number_of_lands_you_control(g: &mut dyn Game, item: &StackItem, subtype: Subtype, kind: &'static str) -> Result<u32, Suspend> {
    let you = item.controller;
    let lands: Vec<ObjectId> = g.permanents_of(you).into_iter().filter(|&id| g.chars(id).has_subtype(subtype)).collect();
    let chosen = choose::select(g, you, item.object, Purpose::ReturnToHand, lands, select::cards(select::ANY_NUMBER).called(kind))?;
    g.return_to_hand(&chosen);
    Ok(chosen.len() as u32)
}
