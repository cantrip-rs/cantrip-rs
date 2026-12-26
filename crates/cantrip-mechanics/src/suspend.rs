//! Suspend (CR 702.62a): "Rather than cast this card from your hand, you may pay [cost] and exile it with N time
//! counters on it. At the beginning of your upkeep, remove a time counter from it. When the last is removed, cast it
//! without paying its mana cost." Lotus Bloom and Rift Bolt print it.
//!
//! A card with suspend sets `suspend: Some(SuspendDef { count, cost })` and lists `ability(cost, text)`: the special
//! action (CR 116.2) of exiling it from the hand whenever it could be cast. A card that prints "Suspend X" lists
//! `x_ability(cost, text)`, whose X is announced as the action is taken, and gives `count: 0`. Printing suspend gives the
//! card the keyword (`Keyword::Suspend`, `CardDef::printed_keywords`); a card that gains suspend (Delay, Epochrasite) is given it
//! by an effect (`EffectKind::AddKeywords`). Either way the layers give an object with the keyword suspend's two triggered abilities,
//! which function in exile (`cantrip_api::intrinsic::SUSPEND_UPKEEP`, `SUSPEND_CAST`), and so is the haste a creature spell
//! cast by the second gains until its caster loses control of it (`intrinsic::SUSPEND_HASTE`, carried to the permanent it
//! becomes, CR 400.7a).

use cantrip_api::*;

/// "If this card is suspended" and "a suspended card" (CR 702.62b): in exile, with suspend, and with a time counter on it.
pub use cantrip_api::intrinsic::{is_suspended, suspended};

/// "Exile [this card] with N time counters on it" (CR 702.62a, 122.1): the card is exiled and, only if it really is in exile
/// afterwards (a replacement effect may have sent it elsewhere), the counters go on the object it became there. The special
/// action of suspend and the resolving spells that print it - Chronomantic Escape and Rousing Refrain, Arc Blade, Cyclical
/// Evolution - exile their own card this way, and so does Taigam's flurry for the spell it is about. The object in exile, or
/// nothing if the card did not end up there.
pub fn exile_with_time_counters(g: &mut dyn Game, card: ObjectId, count: u8) -> Option<ObjectId> {
    exile_with_that_many_time_counters(g, card, i32::from(count))
}

/// `exile_with_time_counters` for a number the game gives: the X of "Suspend X", "a number of time counters on it equal to its
/// mana value" (The Wedding of River Song). With none to put on it, the card is exiled all the same.
pub fn exile_with_that_many_time_counters(g: &mut dyn Game, card: ObjectId, count: i32) -> Option<ObjectId> {
    let exiled = g.exile(card);
    if !g.obj(exiled).zone.is(ZoneKind::Exile) {
        return None;
    }
    g.add_counters(exiled, CounterKind::Time, count);
    Some(exiled)
}

/// `exile_with_time_counters` for the cards or the permanent one instruction exiles, together (CR 101.4): each card a dead merged
/// permanent became (CR 731.3c), or a creature still on the battlefield. The objects in exile, each with `count` time counters;
/// a replacement effect may have sent one elsewhere. Epochrasite and Sinister Concierge print it.
pub fn exile_all_with_time_counters(g: &mut dyn Game, objects: &[ObjectId], count: i32) -> Vec<ObjectId> {
    let exiled: Vec<ObjectId> = g.exile_all(objects).into_iter().filter(|&card| g.obj(card).zone.is(ZoneKind::Exile)).collect();
    let counters: Vec<(ObjectId, CounterKind, i32)> = exiled.iter().map(|&card| (card, CounterKind::Time, count)).collect();
    g.add_counters_together(&counters);
    exiled
}

/// "If it doesn't have suspend, it gains suspend" (CR 702.62a, 611.2a), of a card in exile: for as long as it stays there; a card
/// that has suspend already keeps its own. `source` is what gives it. Taigam's spell, the cards The Tenth Doctor, The Parting of
/// the Ways and The Wedding of River Song exile.
pub fn gains_suspend_if_it_lacks_it(g: &mut dyn Game, source: ObjectId, card: ObjectId) {
    if !g.chars(card).keywords.has(Keyword::Suspend) {
        g.add_effect(source, card, EffectKind::AddKeywords(Keywords::of(&[Keyword::Suspend])), Duration::Indefinite);
    }
}

fn suspend(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = g.card(g.obj(item.object).card).suspend.map_or(0, |s| s.count);
    exile_with_time_counters(g, item.object, count);
    Ok(())
}

pub const fn ability(cost: ManaCost, text: &'static str) -> AbilityDef {
    cantrip_api::ability(Cost::mana(cost), suspend, text)
        .timing(Timing::AsCast)
        .from(ZoneKind::Hand)
        .special_action()
}

/// The X announced for the action is kept on the card (`GameState`'s `Obj::x`), read before the card changes zones.
fn suspend_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.obj(item.object).x as i32;
    exile_with_that_many_time_counters(g, item.object, x);
    Ok(())
}

/// "Suspend X-[cost with {X}]. X can't be 0." (CR 702.62a, 107.3a): `ability`, exiling the card with as many time counters as the X
/// announced for its cost, from 1. Aeon Chronicler, Detritivore, Fungal Behemoth and Roiling Horror print it.
pub const fn x_ability(cost: ManaCost, text: &'static str) -> AbilityDef {
    cantrip_api::ability(Cost::mana(cost), suspend_x, text)
        .timing(Timing::AsCast)
        .from(ZoneKind::Hand)
        .special_action()
        .x_cant_be_zero()
}

/// "Target suspended card" (CR 115.1, 702.62b), whoever owns it, as the filter of a target.
pub fn suspended_card(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if is_suspended(q, id))
}

/// "Target permanent or suspended card" (CR 115.1, 702.62b).
fn permanent_or_suspended_card(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    t.object().is_some_and(|id| crate::targets::permanent(q, id)) || suspended_card(q, asker, t)
}

/// "Target permanent with a time counter on it or suspended card" (CR 115.1, 702.62b).
fn permanent_with_a_time_counter_or_suspended_card(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    permanent_or_suspended_card(q, asker, t) && t.object().is_some_and(|id| q.obj(id).counters(CounterKind::Time) > 0)
}

/// "Remove two time counters from" the target (CR 122.1), as many as it has if it has fewer (CR 609.3).
fn remove_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(id) = crate::targets::object(g, item, 0) {
        g.remove_counters(id, CounterKind::Time, 2);
    }
    Ok(())
}

/// "Put two time counters on" the target (CR 122.1).
fn put_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(id) = crate::targets::object(g, item, 0) {
        g.add_counters(id, CounterKind::Time, 2);
    }
    Ok(())
}

/// "Choose one — Remove two time counters from target permanent or suspended card, or put two time counters on target permanent with a time
/// counter on it or suspended card" (CR 700.2, 122.1), the modes of a triggered ability. Shivan Sand-Mage and Timebender print it.
pub static REMOVE_OR_PUT_TWO_TIME_COUNTERS: ModalDef = modes(&[
    mode(remove_two, "Remove two time counters from target permanent or suspended card.").targets(&[target(permanent_or_suspended_card)]),
    mode(put_two, "Put two time counters on target permanent with a time counter on it or suspended card.")
        .targets(&[target(permanent_with_a_time_counter_or_suspended_card)]),
]);
