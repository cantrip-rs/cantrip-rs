//! Soulbond (CR 702.95): "a keyword that represents two triggered abilities" (CR 702.95a) -
//!
//! - "When this creature enters, if you control both this creature and another creature and both are unpaired, you may pair
//!   this creature with another unpaired creature you control for as long as both remain creatures on the battlefield
//!   under your control" (`WHEN_THIS_ENTERS`), and
//! - "Whenever another creature you control enters, if you control both that creature and this one and both are unpaired,
//!   you may pair that creature with this creature for as long as both remain creatures on the battlefield under your
//!   control" (`WHENEVER_ANOTHER_ENTERS`).
//!
//! Tandem Lookout, Deadeye Navigator, Silverblade Paladin, Wolfir Silverheart, Trusted Forcemage and Nightshade Peddler print
//! it. A card with soulbond lists `SOULBOND` as its `abilities` (or both of its abilities among its others).
//!
//! The pair itself is the core's (`Game::pair`, `Query::paired_with`, CR 702.95b-e): made only of two unpaired creatures
//! still on the battlefield under the ability's controller's control as it resolves (CR 702.95c-d), and broken by the core
//! the moment either changes controller, stops being a creature or leaves the battlefield (CR 702.95e). Each intervening
//! "if" (CR 603.4) is asked as the ability triggers and again as it resolves; the second's is about the creature that
//! entered, the ability's subject, which a `TriggerCondition` is not told of, so its trigger and its effect ask it by the
//! same function. "You may pair" is a choice of up to one creature (`Purpose::Pair`), asked as the ability resolves: none
//! is no pair.
//!
//! What a soulbond card gives "as long as [it] is paired with another creature, each of those creatures ..." is a static
//! ability over `each_of_the_pair` (CR 702.95b).

use crate::select::{Count, Selection};
use cantrip_api::*;

/// Whether `id` is a permanent `player` controls on the battlefield, still the object it was, and unpaired (CR 702.95b):
/// "you control [it] ... and [it is] unpaired".
fn yours_and_unpaired(q: &dyn Query, id: ObjectId, player: PlayerId) -> bool {
    is_live(q, id) && q.obj(id).zone.is(ZoneKind::Battlefield) && q.controller(id) == player && q.paired_with(id).is_none()
}

/// A creature that could be paired as the ability resolves (CR 702.95c): still a creature on the battlefield under `player`'s
/// control.
fn creature_you_control(q: &dyn Query, id: ObjectId, player: PlayerId) -> bool {
    yours_and_unpaired(q, id, player) && q.chars(id).is(CardType::Creature)
}

/// The other unpaired creatures `player` controls (CR 702.95a: "another unpaired creature you control").
fn other_unpaired_creatures(q: &dyn Query, this: ObjectId, player: PlayerId) -> Vec<ObjectId> {
    q.state().battlefield().iter().copied().filter(|&id| id != this && creature_you_control(q, id, player)).collect()
}

/// The first ability's intervening "if" (CR 603.4): "if you control both this creature and another creature and both are
/// unpaired".
fn you_control_it_and_another_creature_both_unpaired(q: &dyn Query, me: &Asker) -> bool {
    yours_and_unpaired(q, me.source, me.controller) && !other_unpaired_creatures(q, me.source, me.controller).is_empty()
}

/// The second ability's intervening "if" (CR 603.4): "if you control both that creature and this one and both are unpaired".
fn you_control_both_unpaired(q: &dyn Query, this: ObjectId, that: ObjectId, player: PlayerId) -> bool {
    yours_and_unpaired(q, this, player) && yours_and_unpaired(q, that, player)
}

/// "Whenever another creature you control enters, if you control both that creature and this one and both are unpaired"
/// (CR 603.6a, 603.4): the creature that entered is the subject.
fn another_creature_you_control_enters_both_unpaired(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = crate::triggers::another_creature_you_control_enters(q, me, event)?;
    let Target::Object(that) = fired.subject else { return None };
    you_control_both_unpaired(q, me.source, that, me.controller).then_some(fired)
}

/// "You may pair `this` with" one of `candidates` (CR 702.95a): asked of `player` as the ability resolves, up to one; the
/// creature chosen, if any.
fn choose_partner(g: &mut dyn Game, player: PlayerId, this: ObjectId, candidates: Vec<ObjectId>) -> Result<Option<ObjectId>, Suspend> {
    let rule = Selection::new(Count::UpTo(1)).called("creature");
    Ok(crate::choose::select(g, player, this, Purpose::Pair, candidates, rule)?.first().copied())
}

/// "You may pair this creature with another unpaired creature you control" (CR 702.95a). The intervening "if" was asked again
/// by the core as it began to resolve; a creature that is no longer one on the battlefield under its controller's control
/// can't be paired (CR 702.95c), so nothing is asked of it.
fn pair_this_with_another(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (this, you) = (item.object, item.controller);
    if !creature_you_control(g, this, you) {
        return Ok(());
    }
    let candidates = other_unpaired_creatures(g, this, you);
    if let Some(other) = choose_partner(g, you, this, candidates)? {
        g.pair(this, other, you);
    }
    Ok(())
}

/// "You may pair that creature with this creature" (CR 702.95a), if both are still unpaired and yours (CR 603.4) and creatures
/// on the battlefield (CR 702.95c).
fn pair_that_with_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (this, you) = (item.object, item.controller);
    let Target::Object(that) = item.subject else { return Ok(()) };
    if !you_control_both_unpaired(g, this, that, you) || !creature_you_control(g, this, you) || !creature_you_control(g, that, you) {
        return Ok(());
    }
    if choose_partner(g, you, this, vec![that])? == Some(that) {
        g.pair(that, this, you);
    }
    Ok(())
}

/// Soulbond's first ability (CR 702.95a).
pub const WHEN_THIS_ENTERS: AbilityDef = triggered(
    when(EventMask::ZONE_CHANGE, crate::triggers::this_enters),
    pair_this_with_another,
    "Soulbond — When this creature enters, if you control both this creature and another creature and both are unpaired, you may pair this creature with another unpaired creature you control for as long as both remain creatures on the battlefield under your control.",
)
.condition(you_control_it_and_another_creature_both_unpaired)
.soulbond();

/// Soulbond's second ability (CR 702.95a).
pub const WHENEVER_ANOTHER_ENTERS: AbilityDef = triggered(
    when_asked(EventMask::ZONE_CHANGE, another_creature_you_control_enters_both_unpaired),
    pair_that_with_this,
    "Soulbond — Whenever another creature you control enters, if you control both that creature and this one and both are unpaired, you may pair that creature with this creature for as long as both remain creatures on the battlefield under your control.",
)
.soulbond();

/// Soulbond (CR 702.95a): both of its abilities, a card's `abilities`.
pub const SOULBOND: [AbilityDef; 2] = [WHEN_THIS_ENTERS, WHENEVER_ANOTHER_ENTERS];

/// "Each of those creatures" of "as long as this creature is paired with another creature, each of those creatures ..." (CR
/// 702.95b), a static ability's `affects`: the source and the creature it is paired with, while it is paired, as creatures
/// the earlier layers leave them. Trusted Forcemage and Wolfir Silverheart (+1/+1, +4/+4), Silverblade Paladin (double
/// strike), Tandem Lookout and Deadeye Navigator (an ability each) print it.
pub fn each_of_the_pair(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.is(CardType::Creature) && q.paired_with(source).is_some_and(|other| affected == source || affected == other)
}
