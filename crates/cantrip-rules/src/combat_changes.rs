//! Effects changing blocking relationships, distinct from declaring blockers.
use cantrip_api::*;
use crate::{Cx, layers::live, ops};
use cantrip_state::Attacker;

fn had_first_strike(cx: &Cx, creature: ObjectId) -> bool {
    cx.g.log.iter().rev()
        .take_while(|r| !matches!(r.event, Event::StepBegan { step: Step::BeginCombat } | Event::TurnBegan { .. }))
        .any(|r| matches!(r.event, Event::CombatFirstStrike { creature: id } if id == creature))
}

/// The attackers a creature blocking `attacker` blocks: it and the rest of its band (CR 702.22h).
fn band_of(attackers: &[Attacker], attacker: &Attacker) -> Vec<ObjectId> {
    attackers.iter().filter(|a| a.id == attacker.id || (attacker.band != 0 && a.band == attacker.band)).map(|a| a.id).collect()
}

/// Creatures that have just arrived enter blocking (CR 509.4), each the attacker named beside it, or, where the effect names none
/// for it (a token a replacement added for the whole event), one its controller chooses among those attacking them. One that is no
/// creature, or is a battle, only enters (CR 506.3a, 506.3f), and so does one whose attacker has left combat or attacks another
/// player (CR 506.3e, 509.4a). What would keep it from being declared as a blocker does not matter (CR 509.4b). The attacker
/// becomes blocked, if it wasn't (CR 509.1h, 509.3c). What is to be announced of it is added to `events`.
pub(crate) fn enter_blocking(cx: &mut Cx, entered: &[(ObjectId, Option<ObjectId>)], events: &mut Vec<Event>) {
    let mut attackers = cx.s().attackers.clone();
    let (mut blocks, mut blockers) = (cx.s().blocks.clone(), cx.s().blockers.clone());
    for &(blocker, named) in entered {
        if !live(cx.s(), blocker) || !cx.s().obj(blocker).zone.is(ZoneKind::Battlefield) { continue; }
        let chars = cx.chars(blocker);
        if !chars.is(CardType::Creature) || chars.is(CardType::Battle) { continue; }
        let controller = cx.s().obj(blocker).controller;
        let theirs = |id: ObjectId| attackers.iter().any(|a| a.id == id && a.defending == controller);
        let chosen = match named {
            Some(attacker) => theirs(attacker).then_some(attacker),
            None => {
                let candidates = attackers.iter().filter(|a| a.defending == controller).map(|a| Target::Object(a.id)).collect();
                match ops::choose_entering_combat(cx, blocker, controller, candidates, "Choose the attacking creature it blocks as it enters blocking.") {
                    Some(Target::Object(attacker)) => Some(attacker),
                    _ => None,
                }
            }
        };
        let Some(chosen) = chosen.and_then(|id| attackers.iter().find(|a| a.id == id)) else { continue };
        let group = band_of(&attackers, chosen);
        blockers.push(blocker);
        for attacker in group {
            blocks.push(Block { blocker, attacker, first_strike: false });
            let (blocker_was, attacker_was) = (in_block(cx, blocker), in_block(cx, attacker));
            events.push(Event::EnteredBlocking { blocker, attacker, blocker_was, attacker_was });
            let a = attackers.iter_mut().find(|a| a.id == attacker).unwrap();
            if !a.blocked {
                a.blocked = true;
                events.push(Event::BecameBlocked { attacker });
            }
        }
    }
    if attackers != cx.s().attackers { cx.st().set_attackers(attackers); }
    if blocks != cx.s().blocks { cx.st().set_blocks(blocks); }
    if blockers != cx.s().blockers { cx.st().set_blockers(blockers); }
}

/// `creature` as it is now, kept for the event of a block it is in (`InBlock`). Asked before the new blocks are set
/// (`GameState::set_blocks`), so the row's blocks are those there were before them (CR 509.3e).
fn in_block(cx: &mut Cx, creature: ObjectId) -> InBlock {
    let chars = cx.chars(creature);
    let row = ops::last_known_from(cx, creature, &chars);
    InBlock(cx.st().last_known_push(row))
}

/// The event of `blocker` blocking `attacker` (CR 509.1g), with what each is as it is made.
pub(crate) fn block_event(cx: &mut Cx, blocker: ObjectId, attacker: ObjectId, declared: bool) -> Event {
    let (blocker_was, attacker_was) = (in_block(cx, blocker), in_block(cx, attacker));
    Event::Blocks { blocker, attacker, declared, blocker_was, attacker_was }
}

pub(crate) fn change_blocks(cx: &mut Cx, removed: &[ObjectId], ending: &[(ObjectId, ObjectId)], starting: &[(ObjectId, ObjectId)]) {
    if removed.is_empty() && ending.is_empty() && starting.is_empty() { return; }
    let before = cx.s().blocks.clone();
    ops::remove_from_combat(cx, removed);
    let mut blocks: Vec<_> = cx.s().blocks.iter().copied()
        .filter(|b| !ending.contains(&(b.blocker, b.attacker))).collect();
    let mut blockers = cx.s().blockers.clone();
    let mut attackers = cx.s().attackers.clone();
    let mut events = Vec::new();
    for &(blocker, attacker) in starting {
        // CR 506.3g: a battle cannot become a blocking creature. No declaration-time tests (untapped, evasion, costs)
        // here: this is the effect's instruction, after any explicit legality condition in the recipe.
        if !live(cx.s(), blocker) { continue; }
        let chars = cx.chars(blocker);
        if !chars.is(CardType::Creature) || chars.is(CardType::Battle) || attackers.iter().any(|a| a.id == blocker) {
            continue;
        }
        let Some(a) = attackers.iter().find(|a| a.id == attacker) else { continue };
        if a.defending != cx.s().obj(blocker).controller { continue; }
        let group = band_of(&attackers, a);
        let first_strike = before.iter().any(|b| b.blocker == blocker && b.first_strike) || had_first_strike(cx, blocker);
        for attacker in group {
            if blocks.iter().any(|b| b.blocker == blocker && b.attacker == attacker) { continue; }
            let first = !blockers.contains(&blocker);
            if first { blockers.push(blocker); }
            blocks.push(Block { blocker, attacker, first_strike });
            // An end/add pair is unchanged unless the creature actually left combat. Jarkeld preserves a shared
            // blocker; Sorrow's Path removes and reassigns it, producing fresh blocking events.
            if removed.contains(&blocker) || !before.iter().any(|b| b.blocker == blocker && b.attacker == attacker) {
                events.push(block_event(cx, blocker, attacker, first));
            }
            let a = attackers.iter_mut().find(|a| a.id == attacker).unwrap();
            if !a.blocked {
                a.blocked = true;
                events.push(Event::BecameBlocked { attacker });
            }
        }
    }
    if attackers != cx.s().attackers { cx.st().set_attackers(attackers); }
    if blocks != cx.s().blocks { cx.st().set_blocks(blocks); }
    if blockers != cx.s().blockers { cx.st().set_blockers(blockers); }
    if events.is_empty() { cx.state_changed(); } else { cx.emit_batch(&events, None); }
}
