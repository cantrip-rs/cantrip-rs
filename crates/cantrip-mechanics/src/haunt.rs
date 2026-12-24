//! Haunt (CR 702.55). On a permanent it means "When this permanent is put into a graveyard from the battlefield, exile it
//! haunting target creature"; on an instant or sorcery, "When this spell is put into a graveyard during its resolution, exile
//! it haunting target creature" (CR 702.55a). The other ability of the card, "When the creature this card haunts dies", then
//! triggers from exile (CR 702.55c). Blind Hunter prints the first, Cry of Contrition the second.
//!
//! That a card haunts a creature is the link its exile already has (`Obj::exiled`, CR 607.2a): it was exiled linked to the
//! creature, by the ability of its own text. Nothing else is kept, and the link ends as the card leaves exile, a new object
//! (CR 400.7).
//!
//! A creature card lists `trigger(text)` among its `abilities`, an instant or sorcery `spell_trigger(text)`, `text` the whole
//! printed line; the other ability is `triggered(THIS_ENTERS_OR_THE_CREATURE_IT_HAUNTS_DIES, ..)` or
//! `triggered(THE_CREATURE_THIS_CARD_HAUNTS_DIES, ..)`.

use crate::{targets, triggers};
use cantrip_api::*;

/// Exiles `card` haunting `creature` (CR 702.55b): linked to it, by the card's own text.
fn exile_haunting(g: &mut dyn Game, card: ObjectId, creature: ObjectId) {
    let text = g.linked_card(g.obj(card).card);
    g.exile_with(&[card], Linked { object: creature, text, acquired: Acquired::OWN }, false);
}

/// "Exile it haunting target creature", of the permanent that died: each card it became (CR 731.3c), if it is still where it
/// was put (CR 400.7). A token has no card left to exile.
fn exile_the_dead(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = targets::object(g, item, 0) {
        for card in g.found_all_after_move(item.object) {
            exile_haunting(g, card, creature);
        }
    }
    Ok(())
}

/// "Exile it haunting target creature", of the resolved spell's card, if it is still in the graveyard (CR 400.7).
fn exile_the_spell_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = targets::object(g, item, 0)
        && is_live(g, item.object)
    {
        exile_haunting(g, item.object, creature);
    }
    Ok(())
}

/// Haunt on a creature (CR 702.55a); `text` is the ability's full text.
pub const fn trigger(text: &'static str) -> AbilityDef {
    triggered(triggers::THIS_DIES, exile_the_dead, text).targets(&[targets::CREATURE])
}

/// "When this spell is put into a graveyard during its resolution" (CR 702.55a, 608.2n): a spell that is countered, or that
/// doesn't resolve as its targets are illegal (CR 608.2b), is not.
/// That the zone is a graveyard is `spell_trigger`'s to say: the ability functions in no other.
fn this_spell_was_put_into_a_graveyard_resolving(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, from, reason: ZoneReason::Resolve, .. }
            if *new == source && from.is(ZoneKind::Stack) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// Haunt on an instant or sorcery (CR 702.55a), which triggers in the graveyard the card was put into (CR 113.6k); `text` is
/// the ability's full text.
pub const fn spell_trigger(text: &'static str) -> AbilityDef {
    triggered(when(EventMask::ZONE_CHANGE, this_spell_was_put_into_a_graveyard_resolving), exile_the_spell_card, text)
        .functions_in(IN_A_GRAVEYARD)
        .targets(&[targets::CREATURE])
}

/// The creature this card haunts (CR 702.55b), if it haunts one: the object its haunt ability targeted, whether or not that is
/// still a creature. A card is exiled linked by its own text only as it haunts; one another object exiled is linked by that
/// object's text, and an encoded card by cipher.
fn haunts(q: &dyn Query, card: ObjectId) -> Option<ObjectId> {
    let obj = q.obj(card);
    let link = obj.exiled.filter(|l| !l.encoded && l.text == q.linked_card(obj.card))?;
    (obj.zone.is(ZoneKind::Exile) && obj.became.is_none()).then_some(link.by)
}

fn the_creature_it_haunts_dies(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, to, .. }
            if from.is(ZoneKind::Battlefield) && to.is(ZoneKind::Graveyard) && haunts(q, source) == Some(*old) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

fn enters_or_the_creature_it_haunts_dies(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    triggers::this_enters(q, source, event).or_else(|| the_creature_it_haunts_dies(q, source, event))
}

/// "When the creature this card haunts dies": it triggers in exile (CR 702.55c).
pub const THE_CREATURE_THIS_CARD_HAUNTS_DIES: Trigger =
    when(EventMask::ZONE_CHANGE, the_creature_it_haunts_dies).functions_in(ZoneKinds::of(&[ZoneKind::Exile]));

/// "When this creature enters or the creature it haunts dies": one ability, which triggers on the battlefield for the first
/// and in exile for the second (CR 702.55c).
pub const THIS_ENTERS_OR_THE_CREATURE_IT_HAUNTS_DIES: Trigger = when(EventMask::ZONE_CHANGE, enters_or_the_creature_it_haunts_dies)
    .functions_in(ZoneKinds::of(&[ZoneKind::Battlefield, ZoneKind::Exile]));
