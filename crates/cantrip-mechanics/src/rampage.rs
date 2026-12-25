//! Rampage (CR 702.23): one trigger when this creature becomes blocked, with its bonus calculated at resolution.
//! Chromium, Craw Giant, Marhault Elsdragon and Wolverine Pack print it. Multiple instances trigger separately.

use cantrip_api::*;

/// "Whenever this creature becomes blocked" (CR 509.3c): once, however many creatures block it. Rampage and afflict trigger on it.
pub fn this_becomes_blocked(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameBlocked { attacker } if *attacker == source => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever a creature you control becomes blocked" (CR 509.3c, 603.2): the creature that became blocked is the subject, once
/// for it however many creatures block it. General Marhault Elsdragon and Norin, Swift Survivalist print it, and Hezrou asks it
/// once for blocks declared together.
pub fn creature_you_control_becomes_blocked(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let Event::BecameBlocked { attacker } = event else { return None };
    if q.controller(*attacker) == asker.controller && q.chars(*attacker).is(CardType::Creature) {
        return Fired::about(Target::Object(*attacker));
    }
    None
}

/// "It gets +P/+T until end of turn for each creature blocking it" (CR 608.2h, 611.2a) of an ability that triggers when a creature
/// becomes blocked: the creature the trigger is about, or this creature when it is about nothing, gets P/T for each creature
/// still blocking it as the ability resolves. Sparring Golem, Gang of Elk, Rabid Elephant and Elvish Berserker print it of
/// themselves, General Marhault Elsdragon and Spined Sliver of the creature that became blocked.
pub fn becomes_blocked_gets_for_each_blocker<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creature = item.subject.object().unwrap_or(item.object);
    let blockers = g.creatures_blocking(creature).len() as i32;
    if blockers > 0 {
        crate::pump(g, item.object, creature, P * blockers, T * blockers);
    }
    Ok(())
}

/// "Each creature blocking it gets +P/+T until end of turn" (CR 611.2c): the creatures blocking this one as the ability resolves,
/// or as it last was if it has left the battlefield (CR 608.2h), all in one instruction. Plague Wight, Baneblade Scoundrel and
/// its other face Baneclaw Marauder print it (-1/-1).
pub fn each_creature_blocking_this_gets<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let blockers = g.creatures_blocking(item.object);
    instruction(g, |g| {
        for blocker in blockers {
            crate::pump(g, item.object, blocker, P, T);
        }
    });
    Ok(())
}

/// "[A creature] deals `n` damage to each creature blocking it" (CR 120.2, 120.3): one damage event from `creature` to every creature
/// blocking it as the effect is carried out, or that was blocking it as it last existed if it has left the battlefield
/// (CR 608.2h). Battle-Scarred Goblin (1), Fire Juggler (4) and Trailblazer's Torch (2, the equipped creature) print it.
pub fn damage_each_creature_blocking(g: &mut dyn Game, creature: ObjectId, n: u32) {
    let hits: Vec<_> = g.creatures_blocking(creature).into_iter().map(|b| (creature, Target::Object(b), n)).collect();
    g.damage_together(&hits);
}

/// Count the creatures still blocking the source when the ability resolves (CR 702.23b), not as it triggers.
fn grow<const N: u8>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let blockers = g.state().blocks.iter().filter(|b| b.attacker == item.object).count();
    let bonus = if blockers > 1 { (blockers - 1) as i32 * i32::from(N) } else { 0 };
    if bonus != 0 { crate::pump(g, item.object, item.object, bonus, bonus); }
    Ok(())
}

/// "Rampage N" (CR 702.23a-c): list each printed instance separately among the creature's abilities.
pub const fn trigger<const N: u8>(text: &'static str) -> AbilityDef {
    triggered(when(EventMask::BECAME_BLOCKED, this_becomes_blocked), grow::<N>, text).keyword_family(KeywordFamily::Rampage)
}
