//! Replicate [cost] (CR 702.56a): "As an additional cost to cast this spell, you may pay [cost] any number of times.
//! When you cast this spell, if a replicate cost was paid for it, copy it for each time its replicate cost was paid. If
//! the spell has targets, you may choose new targets for any of the copies." Lose Focus prints it.
//!
//! A card with replicate gives the cost as a multi `kicker` and lists `trigger(text)` among its `abilities`. One whose cost is to tap a
//! permanent gives it as its `optional_cost`, `by_tapping(filter)`, and lists `trigger_by_tapping(text)` (Exterminate!).
//!
//! Replicate another object gives a spell (Hugh, First of Many's "artifact spells you cast have replicate {2}{U}") is
//! `granted(cost, text)`: the giving card lists it among its `delayed` abilities and grants it with
//! `cantrip_mechanics::statics::grant_delayed_ability`. The cost is an optional additional cost paid any number of times
//! (`OptionalCost::repeated`), which the core offers beside the spell's own and counts for each instance apart (CR 601.2b,
//! 702.56a-b, `Event::PaidRepeatedly`); each payment of an instance copies the spell as that instance's trigger resolves.

use cantrip_api::*;

/// "When you cast this spell, if a replicate cost was paid for it" (CR 603.4): it functions on the stack, and an unpaid
/// cast triggers nothing. The count is fixed as it triggers, from the cast itself.
fn replicated(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, .. } if *spell == source && q.obj(source).kicked > 0 => {
            Some(Fired { subject: Target::None, data: [q.obj(source).kicked, 0] })
        }
        _ => None,
    }
}

/// Copies the spell once for each time the replicate cost was paid, each copy offered new targets (CR 707.10c).
fn copy_per_payment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.copy_spell_times(item.object, item.controller, true, item.data[0])?;
    Ok(())
}

pub const fn trigger(text: &'static str) -> AbilityDef {
    triggered(when_this_spell_is_cast(replicated), copy_per_payment, text)
}

/// "Replicate - Tap an untapped [permanent] you control" (CR 702.56a), the cost: paying it any number of times is tapping that many of
/// them, one optional cost that taps one or more. Exterminate! prints it.
pub const fn by_tapping(filter: ObjectFilter) -> OptionalCost {
    OptionalCost::new(tap_one_or_more(filter))
}

/// The triggered ability of a spell whose replicate cost is `by_tapping`.
pub const fn trigger_by_tapping(text: &'static str) -> AbilityDef {
    triggered(when_this_spell_is_cast(replicated_by_tapping), copy_per_payment, text)
}

/// `replicated` for a cost paid `by_tapping`: each permanent tapped for it is one time it was paid.
fn replicated_by_tapping(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    if !matches!(event, Event::SpellCast { spell, .. } if *spell == source) {
        return None;
    }
    let times = q.history().spell_cost_objects(source, CostOrigin::Optional, CostPart(0)).count() as u32;
    (times > 0).then_some(Fired { subject: Target::None, data: [times, 0] })
}

/// Replicate another object gives a spell (CR 702.56a-b): "It has replicate [cost]". The cost is an optional additional
/// cost paid any number of times (`OptionalCost::repeated`), and the spell is copied once for every payment of this
/// instance, the count the cast recorded for it. Hugh, First of Many prints it.
pub const fn granted(cost: ManaCost, text: &'static str) -> AbilityDef {
    paid_as_it_is_cast(OptionalCost::repeated(cost), copy_per_granted_payment, text)
}

/// `granted` with "the replicate cost is equal to its mana cost" (CR 202.1, 702.56a): whatever the spell itself is cast for, each
/// payment is the mana cost the spell has (`OptionalCost::repeated_for_its_mana_cost`). Ian Chesterton prints it.
pub const fn granted_for_its_mana_cost(text: &'static str) -> AbilityDef {
    paid_as_it_is_cast(OptionalCost::repeated_for_its_mana_cost(), copy_per_granted_payment, text)
}

/// "Copy it for each time its replicate cost was paid. If the spell has any targets, you may choose new targets for the
/// copies" (CR 702.56b, 707.10c): a copy of a permanent spell becomes a token as it resolves (CR 707.10f). The times are
/// this instance's own (CR 702.56b), which the core gives the trigger as it fires (`Event::PaidRepeatedly`).
fn copy_per_granted_payment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.copy_spell_times(item.object, item.controller, true, item.data[0])?;
    Ok(())
}
