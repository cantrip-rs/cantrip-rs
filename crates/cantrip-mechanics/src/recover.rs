//! Recover [cost] (CR 702.59a): "When a creature is put into your graveyard from the battlefield, you may pay [cost]. If you do,
//! return this card from your graveyard to your hand. Otherwise, exile this card." It works only while the card is in a
//! graveyard. Controvert, Garza's Assassin, Grim Harvest, Icefall, Krovikan Rot, Resize and Sun's Bounty print it.
//!
//! A card with recover lists `ability(resolve, text)` among its `abilities`, `resolve` calling `pay_or_exile` with the cost.
//! A card put into the graveyard together with the creature was not there to see it (CR 603.10a), and a creature card with
//! recover doesn't trigger for its own death, so "another creature" in Garza's Assassin's reminder text asks nothing more.

use cantrip_api::*;

use crate::{effects, triggers};

/// The recover ability, `text` its printed line and `resolve` what it does: `pay_or_exile` with the card's own cost.
pub const fn ability(resolve: Effect, text: &'static str) -> AbilityDef {
    triggered(triggers::CREATURE_PUT_INTO_YOUR_GRAVEYARD_FROM_THE_BATTLEFIELD, resolve, text).functions_in(IN_A_GRAVEYARD)
}

const PAY: Question =
    Question::new("Recover", "pay {cost} to return {subject} to your hand?", "If you don't, it is exiled", "Pay {cost}", "Exile it");

/// "You may pay [cost]. If you do, return this card from your graveyard to your hand. Otherwise, exile this card." (CR 702.59a,
/// 118.12) as the ability resolves. A card that has left the graveyard by then is a new object, neither returned nor exiled
/// (CR 400.7).
pub fn pay_or_exile(g: &mut dyn Game, item: &StackItem, cost: Cost) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost, &PAY)? {
        effects::return_this_to_hand(g, item)?;
    } else {
        g.exile(item.object);
    }
    Ok(())
}
