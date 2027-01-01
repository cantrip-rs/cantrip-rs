//! Player designations and the dungeon: the monarch (CR 726), the initiative (CR 727) and venturing into a dungeon
//! (CR 701.49, 309); and the triggered ability of rad counters (CR 729). The designations' and the rad counters' abilities have
//! no source (CR 726.2, 727.2, 729.1): the rules put them on the stack themselves, from an object of the rules' own that is in
//! no zone (`settle::inherent`). A room ability has one, the dungeon card (CR 309.4c): a card in the command zone from the
//! venture that puts it there until it leaves the game (CR 309.2a-b), one object all that while, which every effect on cards
//! that aren't on the battlefield reaches through the layers as it reaches any other.

use cantrip_api::intrinsic::{INITIATIVE_TAKEN, INITIATIVE_VENTURE, MONARCH_DRAW, MONARCH_TAKEN, RADIATION};
use cantrip_api::*;
use cantrip_state::{PendingTrigger, Span};

use crate::{Cx, R};

/// The dungeon card `player` owns in the command zone, if any: never more than one (CR 309.3). While there is one, their venture
/// marker is on it (`PlayerState::room`).
pub(crate) fn dungeon_of(cx: &Cx, player: PlayerId) -> Option<ObjectId> {
    cx.cards().dungeon_of(cx.s(), player)
}

/// Puts a dungeon card `player` owns from outside the game into the command zone (CR 309.2a): a new object there (CR 400.7),
/// with the timestamp of its arrival (CR 613.7d).
fn enter_dungeon(cx: &mut Cx, card: CardId, player: PlayerId) -> ObjectId {
    let mut dungeon = Obj::new(card, player, Zone::COMMAND);
    dungeon.timestamp = cx.st().timestamp();
    let id = cx.st().push_obj(dungeon);
    cx.st().zone_push(Zone::COMMAND, id);
    id
}

/// Each player removes their dungeon card from the game, at once, and has no venture marker on one any more (CR 309.4): half of
/// completing it (CR 309.7), the other being `dungeons_completed`. A room ability still on the stack - with a venture past the
/// bottommost room, or a copy (CR 707.10b) - reads the card as it last existed (CR 113.7a, 608.2h), the others still there.
fn remove_dungeons(cx: &mut Cx, dungeons: &[(PlayerId, ObjectId)]) {
    let cards: Vec<(Zone, ObjectId)> = dungeons.iter().map(|&(_, dungeon)| (Zone::COMMAND, dungeon)).collect();
    crate::ops::cease_together(cx, &cards);
    for &(player, _) in dungeons {
        cx.st().update_player(player, |p| p.room = 0);
    }
}

/// Each player has completed the dungeon beside them, which they removed from the game (CR 309.7): from here on, and for nothing
/// that left with or before those cards, they have "completed a dungeon", and what triggers whenever they do (Varis, Silverymoon
/// Ranger) triggers, found among what is there now (CR 603.10). Players who complete theirs at once do it in one event (CR 603.2c).
pub(crate) fn dungeons_completed(cx: &mut Cx, dungeons: &[(PlayerId, CardId)]) {
    let events: Vec<Event> = dungeons.iter().map(|&(player, dungeon)| Event::DungeonCompleted { player, dungeon }).collect();
    cx.emit_batch(&events, None);
}

/// `player`'s venture marker moves into `room` of `dungeon`, theirs, whose room ability triggers (CR 309.4c): the dungeon card
/// is its source and the card's owner controls it. It is a triggered ability like any other (CR 603.2), so what stops abilities
/// triggering or makes them trigger again applies to it (CR 603.2d): "room abilities of dungeons you own trigger an additional
/// time" (Hama Pashar, Ruin Seeker) puts the same room's on the stack again, the marker moved once.
fn move_marker(cx: &mut Cx, player: PlayerId, dungeon: ObjectId, room: u8) {
    cx.st().update_player(player, |p| p.room = room + 1);
    let card = cx.s().obj(dungeon).card;
    let ability = AbilityRef { card, index: room };
    let AbilityDef::Triggered(def) = cx.cards().ability(ability) else { return };
    // The move into the room is no event of the log: a rule is told of the venture that made it.
    let event = Event::Ventured { player };
    let triggering = Triggering { source: dungeon, controller: player, def, permanent: false, looks_back: false, condition: None };
    let mut statics = crate::settle::TriggerStatics::new(None);
    if statics.stop(cx, &event, &triggering) {
        return;
    }
    let mut again = crate::settle::Again::new();
    statics.additional(cx, &event, &triggering, &mut again);
    let trigger = PendingTrigger { chosen: None, cause: None, serial: 0, event_amount: None,
        source: dungeon,
        ability,
        controller: player,
        subject: Target::None,
        data: [0; 2],
        members: Span::default(),
        count: None,
        since: None,
        acquired: Acquired::OWN,
        instance: Acquired::OWN,
        words: None,
    };
    for _ in 0..again.len() {
        cx.st().trigger_push(trigger.clone());
    }
    cx.st().trigger_push(trigger);
}

fn in_game(cx: &Cx, player: PlayerId) -> bool {
    !cx.s().player(player).lost
}

/// Whether `player` can become the monarch (CR 726.4): they are in the game, and no resolved effect says they can't
/// (`EffectKind::CantBecomeMonarch`).
fn can_become_monarch(cx: &Cx, player: PlayerId) -> bool {
    in_game(cx, player) && !cx.s().effects.iter().any(|e| e.kind == EffectKind::CantBecomeMonarch(player))
}

/// A player becomes the monarch (CR 726.1); whoever was stops being it (CR 726.3). Nothing happens to one who is it
/// already, who has left the game or who can't become it.
pub fn become_monarch(cx: &mut Cx, player: PlayerId) {
    if !can_become_monarch(cx, player) || cx.s().player(player).monarch {
        return;
    }
    set_monarch(cx, Some(player));
}

fn set_monarch(cx: &mut Cx, monarch: Option<PlayerId>) {
    for p in cx.s().seats().collect::<Vec<_>>() {
        let is = Some(p) == monarch;
        cx.st().update_player(p, |pl| pl.monarch = is);
    }
    // What watches a player becoming the monarch (Palace Jailer's wait) sees it (CR 726.1).
    if let Some(player) = monarch {
        cx.emit(Event::BecameMonarch { player });
    }
}

/// A monarch who has left the game hands the designation to the active player, or if that is who left, the next
/// player in turn order still in the game who can become it; with no such player there is no monarch (CR 726.4).
pub fn monarch_left(cx: &mut Cx) {
    let Some(leaver) = cx.s().seats().find(|&p| cx.s().player(p).monarch && cx.s().player(p).lost) else { return };
    let order: Vec<PlayerId> = cx.s().apnap().collect();
    let heir = order.into_iter().find(|&p| p != leaver && can_become_monarch(cx, p));
    set_monarch(cx, heir);
}

/// The player with the initiative who has left the game hands it to the active player, or if that is who left, the next
/// player in turn order still in the game, who takes it (CR 727.4) - so ventures into Undercity as any taker does (CR 727.2).
pub fn initiative_left(cx: &mut Cx) {
    let Some(leaver) = cx.s().seats().find(|&p| cx.s().player(p).initiative && cx.s().player(p).lost) else { return };
    let order: Vec<PlayerId> = cx.s().apnap().collect();
    match order.into_iter().find(|&p| p != leaver && in_game(cx, p)) {
        Some(heir) => take_initiative(cx, heir),
        None => cx.st().update_player(leaver, |pl| pl.initiative = false),
    }
}

/// The inherent triggered abilities of the monarch and the initiative (CR 726.2, 727.2), of a player with speed (CR
/// 702.179d) and of rad counters (CR 729.1) that `event` triggers: each the intrinsic ability's index, its controller and what it is about. No object has
/// them, so the rules put them on their way to the stack from an object of their own (`settle::inherent`) - but they are triggered
/// abilities like any other (CR 603.2), looked for over the events as `settle::collect_batch` looks for the others, so what
/// stops abilities triggering or makes them trigger again applies to them (CR 603.2d) and they see the history as it was before
/// the event.
pub(crate) fn inherent_triggers(cx: &Cx, event: &Event) -> Vec<(u8, PlayerId, Target)> {
    let mut found = Vec::new();
    let active = cx.s().turn.active;
    match *event {
        // "At the beginning of the monarch's end step, that player draws a card."
        Event::StepBegan { step: Step::End } if cx.s().player(active).monarch && in_game(cx, active) => {
            found.push((MONARCH_DRAW, active, Target::None));
        }
        // "At the beginning of the upkeep of the player who has the initiative, that player ventures into Undercity."
        Event::StepBegan { step: Step::Upkeep } if cx.s().player(active).initiative && in_game(cx, active) => {
            found.push((INITIATIVE_VENTURE, active, Target::None));
        }
        // "At the beginning of each player's precombat main phase, if that player has one or more rad counters, ..." (CR
        // 729.1): the player whose phase it is is the active player, who controls it; the intervening "if" is asked here and
        // again as it resolves (CR 603.4). Only the first main phase of a turn is a precombat one (CR 505.1a).
        Event::StepBegan { step: Step::PrecombatMain } if cx.s().player(active).rad() > 0 && in_game(cx, active) => {
            found.push((RADIATION, active, Target::None));
        }
        // Taking the initiative ventures into Undercity (CR 727.2), even for one who had it (CR 727.5).
        Event::TookInitiative { player } if in_game(cx, player) => found.push((INITIATIVE_VENTURE, player, Target::None)),
        Event::Damage { source, target: Target::Player(victim), amount, kind, .. } if kind.is_combat() => {
            combat_damage(cx, source, victim, amount, &mut found);
        }
        Event::LifeChange { player, delta, .. } if delta < 0 => {
            if let Some(found_speed) = crate::speed::life_lost(cx, player) {
                found.push(found_speed);
            }
        }
        _ => {}
    }
    found
}

/// Combat damage dealt to the monarch or to the player with the initiative (CR 726.2, 727.2): "whenever a creature
/// deals combat damage to the monarch, its controller becomes the monarch"; "whenever one or more creatures a player
/// controls deal combat damage to the player who has the initiative, the controller of those creatures takes the
/// initiative", once for each such player however many creatures that was.
fn combat_damage(cx: &Cx, source: ObjectId, victim: PlayerId, amount: u32, found: &mut Vec<(u8, PlayerId, Target)>) {
    let player = *cx.s().player(victim);
    if amount == 0 || !(player.monarch || player.initiative) {
        return;
    }
    // A creature, as it last existed (CR 603.10): it may have died dealing the damage.
    let creature = if cx.s().obj(source).zone.is(ZoneKind::Battlefield) {
        crate::layers::chars(cx.cards(), cx.s(), &cx.g.log, source).is(CardType::Creature)
    } else {
        cx.s().last_known(source).is_some_and(|l| l.types.has(CardType::Creature))
    };
    if !creature {
        return;
    }
    let controller = cx.s().obj(source).controller;
    let subject = Target::Player(controller);
    if player.monarch {
        found.push((MONARCH_TAKEN, victim, subject));
    }
    // Once for each player whose creatures dealt it, however many (CR 603.2c): `settle::collect_batch` keeps one per subject.
    if player.initiative {
        found.push((INITIATIVE_TAKEN, victim, subject));
    }
}

/// A player takes the initiative (CR 727.1): whoever had it stops (CR 727.3), and the taker ventures into Undercity
/// (CR 727.2), even one who already had it (CR 727.5).
pub fn take_initiative(cx: &mut Cx, player: PlayerId) {
    if !in_game(cx, player) {
        return;
    }
    for p in cx.s().seats().collect::<Vec<_>>() {
        let is = p == player;
        cx.st().update_player(p, |pl| pl.initiative = is);
    }
    // What watches a player taking it (their venture, CR 727.2) sees it.
    cx.emit(Event::TookInitiative { player });
}

/// The Ring tempts `player` (CR 701.54a, 701.54d), who has their Ring by now (CR 701.54c, `cantrip_mechanics::the_ring`) and
/// has chosen `bearer`, a creature they control, or nothing when they control none. The chosen creature becomes their
/// Ring-bearer (CR 701.54b, `Marks::ring_bearer`) and whichever permanent was stops being it; then the Ring has tempted
/// them, even if choosing was impossible (CR 701.54d). Both are events: "whenever you choose a creature as your
/// Ring-bearer" sees the choice even of the creature that was already (CR 701.54a: "it may be the current one"), and the
/// history's count of the temptations is how many abilities their Ring has (CR 701.54c).
pub fn ring_tempts(cx: &mut Cx, player: PlayerId, bearer: Option<ObjectId>) {
    let bearer = bearer.filter(|&id| {
        let o = cx.s().obj(id);
        o.zone.is(ZoneKind::Battlefield) && o.became.is_none() && o.controller == player && cx.chars(id).is(CardType::Creature)
    });
    if let Some(creature) = bearer {
        // "Until another creature becomes your Ring-bearer" (CR 701.54a): only the one that was this player's stops, a phased-out
        // one too (CR 702.26b: it is still the object it was, and would phase in with the designation).
        let s = cx.s();
        let former: Vec<ObjectId> = s
            .battlefield()
            .iter()
            .chain(s.zone(Zone::PHASED_OUT))
            .copied()
            .filter(|&id| id != creature && s.obj(id).marks.ring_bearer && s.obj(id).controller == player)
            .collect();
        for id in former {
            cx.st().update_obj(id, |o| o.marks.ring_bearer = false);
        }
        if !cx.s().obj(creature).marks.ring_bearer {
            cx.st().update_obj(creature, |o| o.marks.ring_bearer = true);
        }
        cx.emit(Event::RingBearerChosen { player, creature });
    }
    cx.emit(Event::RingTempted { player, bearer });
}

/// `player` ventures into Undercity (CR 701.49d), as the initiative has them do (CR 727.2): the one dungeon they may enter.
pub fn venture(cx: &mut Cx, player: PlayerId) -> R<()> {
    venture_into(cx, player, cx.cards().undercity.as_slice())
}

/// `player` ventures into the dungeon (CR 701.49a-c): any dungeon but Undercity is theirs to enter (`CardTable::dungeons`).
pub fn venture_into_the_dungeon(cx: &mut Cx, player: PlayerId) -> R<()> {
    venture_into(cx, player, &cx.cards().dungeons)
}

/// Venturing (CR 701.49): enter one of `dungeons` at its topmost room, the player's choice (CR 309.2a); or from a room of the
/// dungeon they are in, whichever that is (CR 701.49d), move on along an arrow, the player's choice where there are two (CR
/// 309.5a); or from the bottommost room complete it (CR 309.7) and enter another (CR 701.49c). The room moved into triggers its
/// ability (CR 309.4c). Nothing happens to a player who can't venture now (CR 101.2, `CardDef::cant_venture`).
fn venture_into(cx: &mut Cx, player: PlayerId, dungeons: &'static [CardId]) -> R<()> {
    if !in_game(cx, player) || crate::static_rules::cant_venture(cx, cx.cards(), player) {
        return Ok(());
    }
    let mut dungeon = dungeon_of(cx, player);
    let mut room = 0u8;
    if let Some(inside) = dungeon {
        let card = cx.s().obj(inside).card;
        let arrows = cx.card(card).dungeon[cx.s().player(player).room as usize - 1];
        match arrows.len() {
            0 => {
                // Out of the bottommost room: the card is removed, which completes it, and only then is a dungeon card entered
                // from the top, a new object (CR 701.49c).
                remove_dungeons(cx, &[(player, inside)]);
                dungeons_completed(cx, &[(player, card)]);
                dungeon = None;
            }
            1 => room = arrows[0],
            _ => {
                // One who leaves the game as they are asked takes the dungeon card and their marker with them (CR 800.4a, 309.4).
                let Some(chosen) = choose_way(cx, player, arrows.iter().map(|&r| Label::Card(card, r)).collect())? else { return Ok(()) };
                room = arrows[chosen];
            }
        }
    }
    let dungeon = match (dungeon, dungeons) {
        (Some(inside), _) => inside,
        (None, []) => return Ok(()),
        (None, &[only]) => enter_dungeon(cx, only, player),
        (None, _) => {
            let Some(chosen) = choose_way(cx, player, dungeons.iter().map(|&d| Label::Name(d)).collect())? else { return Ok(()) };
            enter_dungeon(cx, dungeons[chosen], player)
        }
    };
    move_marker(cx, player, dungeon, room);
    cx.emit(Event::Ventured { player });
    Ok(())
}

/// Which of `ways` a player who ventures takes: a dungeon to enter, or a room an arrow leads to. None for one who leaves the game
/// as they are asked.
fn choose_way(cx: &mut Cx, player: PlayerId, ways: Vec<Label>) -> R<Option<usize>> {
    let source = cx.resolving().map_or(ObjectId(0), |i| i.object);
    let count = ways.len();
    let eligible: Vec<u8> = (0..count as u8).collect();
    let ask = RequestKind::ChooseModes { source, modes: ways, eligible, count: 1, at_most: 0, affordable: Vec::new(), additional_cost: false, repeat: false, pawprints: Vec::new() };
    Ok(match cx.ask_rule(player, ask)? {
        None => None,
        Some(Answer::Modes(m)) => Some(usize::from(m.first().copied().unwrap_or(0)).min(count - 1)),
        Some(_) => Some(0),
    })
}

/// State-based action (CR 309.6, 704.5t): a player whose venture marker is on the bottommost room of a dungeon card removes it
/// from the game, unless the card is the source of a room ability that has triggered but not yet left the stack: one waiting to
/// be put there too, as this check comes before that (CR 704.3), but not a copy of one, which didn't trigger (CR 707.10). Who
/// did, and which dungeon: they complete it (CR 309.7), which the caller says (`dungeons_completed`) once what else the check does
/// is done, all of it one event (CR 704.3).
#[must_use]
pub(crate) fn finished_dungeons_removed(cx: &mut Cx) -> Vec<(PlayerId, CardId)> {
    // Nobody is in a dungeon, nearly always.
    if cx.s().players.iter().all(|p| p.room == 0) {
        return Vec::new();
    }
    let mut finished = Vec::new();
    for p in cx.s().seats().collect::<Vec<_>>() {
        let Some(dungeon) = dungeon_of(cx, p) else { continue };
        let s = cx.s();
        if !cx.card(s.obj(dungeon).card).dungeon[s.player(p).room as usize - 1].is_empty()
            || crate::settle::triggered_waiting(cx, dungeon, false, |_| true)
        {
            continue;
        }
        finished.push((p, dungeon));
    }
    remove_dungeons(cx, &finished);
    finished.into_iter().map(|(p, dungeon)| (p, cx.s().obj(dungeon).card)).collect()
}

/// The designations a static keyword ability gives "any time" the board allows it, for the rest of the game: the city's
/// blessing (ascend on a permanent, CR 702.131b: ten or more permanents) and an enduring story (storied, CR 702.195a:
/// three or more permanents that are artifacts, Sagas and/or legendary, each counted once however many of those it is).
/// A player gets one only while they control a permanent with the keyword that has not lost its abilities, and keeps it
/// whatever they control afterwards (CR 702.131c, 702.195b). Checked with the state-based actions, and as each event
/// happens before the abilities it triggers are looked for, so continuous effects that read the designation apply to
/// that look (CR 702.131d, 702.195c). The board is counted only for a player a permanent with one of the keywords works
/// for and who lacks its designation. A face-down permanent (CR 708.2) is the face-down values' copy, so it has neither
/// keyword and, a nameless 2/2 with no supertypes, counts toward a story only if an effect makes it an artifact.
/// Whether anyone got one.
pub fn keyword_designations(cx: &mut Cx) -> bool {
    crate::takeback::settled(cx, crate::takeback::Rule::Designations, designations_given)
}

/// "If you control ten or more permanents and you don't have the city's blessing, you get the city's blessing for the rest of
/// the game" (CR 702.131a-b) for `player`: at once, on the board as it is. What ascend does each time a permanent's ability
/// applies (`keyword_designations`) and as the instant or sorcery spell that has it follows its instructions. A phased-out
/// permanent isn't on the battlefield (CR 702.26b), nor is the spell. Whether they got it.
pub fn ascend(cx: &mut Cx, player: PlayerId) -> bool {
    let p = cx.s().player(player);
    if p.lost || p.citys_blessing || cx.s().battlefield().iter().filter(|&&id| cx.s().obj(id).controller == player).count() < 10 {
        return false;
    }
    cx.st().update_player(player, |pl| pl.citys_blessing = true);
    true
}

fn designations_given(cx: &mut Cx) -> bool {
    // Bit `p` of each: player `p` controls a permanent with the keyword and does not have its designation.
    let (mut blessing, mut story) = (0u32, 0u32);
    for &id in cx.s().battlefield() {
        let obj = cx.s().obj(id);
        if !cx.cards().texts(cx.s(), obj).any(|c| cx.cards().designators[c.0 as usize]) {
            continue;
        }
        // A merged permanent has its other components' keywords too (CR 702.140e).
        let (ascend, storied) = cx.cards().texts(cx.s(), obj).fold((false, false), |(a, st), c| (a || cx.card(c).ascend, st || cx.card(c).storied));
        let p = obj.controller;
        let player = cx.s().player(p);
        if player.lost || cx.lost_all_abilities(id) {
            continue;
        }
        if ascend && !player.citys_blessing {
            blessing |= 1 << p.index();
        }
        if storied && !player.enduring_story {
            story |= 1 << p.index();
        }
    }
    if blessing | story == 0 {
        return false;
    }
    let mut got = false;
    for p in cx.s().seats().collect::<Vec<_>>() {
        let bit = 1u32 << p.index();
        if (blessing | story) & bit == 0 {
            continue;
        }
        if blessing & bit != 0 {
            got |= ascend(cx, p);
        }
        if story & bit != 0 {
            let storied = cx
                .s()
                .battlefield()
                .iter()
                .filter(|&&id| cx.s().obj(id).controller == p)
                .filter(|&&id| {
                    let chars = cx.chars(id);
                    chars.is(CardType::Artifact) || chars.has_subtype(Subtype::Saga) || chars.supertypes.legendary
                })
                .take(3)
                .count();
            if storied >= 3 {
                cx.st().update_player(p, |pl| pl.enduring_story = true);
                got = true;
            }
        }
    }
    got
}
