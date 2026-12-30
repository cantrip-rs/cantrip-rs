//! Aura swap [cost] (CR 702.65a): "[Cost]: You may exchange this permanent with an Aura card in your hand." If either half of
//! the exchange can't be completed, the ability has no effect (CR 702.65b). Arcanum Wings prints it.
//!
//! A card with aura swap lists `aura_swap(cost, text)` among its `abilities`; `text` is the ability's full text, which a
//! scenario's `Ability:` matches.

use crate::{choose, select};
use cantrip_api::*;

/// The exchange (CR 701.12e): the Aura card enters attached to what this Aura enchants as this Aura goes to your hand, both at once. Only an
/// Aura card that could enchant that is offered. Neither half happens without the other, so nothing does if this Aura has left the
/// battlefield, phased out (CR 702.26b), is a token, which is no card (CR 111.6), or you don't own it (CR 701.12d: cards in two
/// zones are exchanged only if one player owns them all). Who controls it by then makes no difference.
fn exchange_with_an_aura_in_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (this, you) = (item.object, item.controller);
    let yours = !g.obj(this).token && g.obj(this).owner == you;
    let Some(host) = g.attached_to(this).filter(|_| yours) else { return Ok(()) };
    let hand = g.state().zone(Zone::hand(you)).to_vec();
    let auras: Vec<ObjectId> =
        hand.iter().copied().filter(|&id| g.chars(id).has_subtype(Subtype::Aura) && g.could_enter_attached(id, you, host)).collect();
    let rule = Selection::listed(select::up_to(1), &hand, auras).called("Aura");
    if let Some(&aura) = choose::select(g, you, this, Purpose::PutOntoBattlefield, hand, rule)?.first() {
        g.put_onto_battlefield_attached_and_into_hand(aura, you, host, this)?;
    }
    Ok(())
}

/// Aura swap `mana` (CR 702.65a).
pub const fn aura_swap(mana: ManaCost, text: &'static str) -> AbilityDef {
    ability(Cost::mana(mana), exchange_with_an_aura_in_hand, text)
}
