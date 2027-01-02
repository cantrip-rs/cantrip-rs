//! Phasing (CR 702.26): a permanent's phased-in or phased-out status (CR 110.5). A phased-out permanent is treated as though
//! it does not exist (CR 702.26b), so it is kept off the battlefield's list - which everything that looks at the battlefield
//! reads - in `Zone::PHASED_OUT`, as the same object it was (CR 702.26d): its counters, status, damage, attachments and
//! the effects that apply to it stay with it, a token goes on existing, and neither phasing out nor phasing in is a zone
//! change, so no "leaves" or "enters" ability sees it, and no "becomes attached" or "unattached" one (CR 702.26j).

use cantrip_api::*;
use cantrip_state::Phased;

use crate::Cx;
use crate::layers::live;

/// Whether `id` is still on the battlefield as the object it was, phased in or out: phasing out is no leaving
/// (CR 702.26d), so "until [it] leaves the battlefield" (CR 610.3, 610.4) goes on while it is phased out.
pub fn still_on_battlefield(s: &GameState, id: ObjectId) -> bool {
    live(s, id) && (s.obj(id).zone.is(ZoneKind::Battlefield) || s.obj(id).zone.is(ZoneKind::PhasedOut))
}

/// The permanents attached to any of `hosts`, and those attached to them, found in `list`: one of `hosts` too, if it is attached
/// to another (CR 702.26h).
fn attached_to_any(s: &GameState, list: &[ObjectId], hosts: &[ObjectId], only: impl Fn(ObjectId, &Obj) -> bool) -> Vec<ObjectId> {
    let mut found: Vec<ObjectId> = Vec::new();
    let mut frontier: Vec<ObjectId> = hosts.to_vec();
    while let Some(host) = frontier.pop() {
        for &id in list {
            let obj = s.obj(id);
            if obj.attached_to == Some(host) && only(id, obj) && !found.contains(&id) {
                found.push(id);
                frontier.push(id);
            }
        }
    }
    found
}

/// Phases `permanents` out, all at once (CR 702.26b): each phased-in permanent among them that is still on the battlefield,
/// and with it, indirectly, every Aura, Equipment and Fortification attached to it, and those attached to them (CR
/// 702.26g); one that would phase out both ways phases out only indirectly (CR 702.26h). Each is removed from combat (CR
/// 506.4). `until_leaves` is "phases out until [that permanent] leaves the battlefield" (CR 610.4): nothing phases out if
/// it has already left (CR 610.4b; Oubliette's ruling), and what does phases in only once it has (`phase_in_returning`),
/// tapped if `tapped_as_it_returns`. One that can't phase out (CR 101.2, `static_rules::cant_phase_out`) stays, and with it
/// what is attached to it.
pub fn phase_out(cx: &mut Cx, permanents: &[ObjectId], until_leaves: Option<ObjectId>, tapped_as_it_returns: bool) {
    // Expiring effects, moving every permanent and settling control form one phasing instruction.
    cx.instruction(|cx| as_one_event(cx, true, |cx| phase_out_event(cx, permanents, until_leaves, tapped_as_it_returns)), |_| true);
}

/// "[These permanents] phase out until [`source`] leaves the battlefield" (CR 610.4), all at once: which of `permanents` phased out,
/// directly or with what they are attached to (CR 702.26g). One phased out already, or that can't phase out, is not among them.
pub fn phase_out_all_until_leaves(cx: &mut Cx, permanents: &[ObjectId], source: ObjectId) -> Vec<ObjectId> {
    let is_in = |cx: &Cx, id: ObjectId, zone: ZoneKind| live(cx.s(), id) && cx.s().obj(id).zone.is(zone);
    let mut phased: Vec<ObjectId> = permanents.iter().copied().filter(|&id| is_in(cx, id, ZoneKind::Battlefield)).collect();
    phase_out(cx, &phased, Some(source), false);
    phased.retain(|&id| is_in(cx, id, ZoneKind::PhasedOut));
    phased
}

/// Phases permanents in, out or both by `phase`, which records and returns what phased, and looks for what that triggers as
/// one event once it is done (CR 603.2c, 603.3). An ability that triggers on a permanent phasing out looks back: it is asked
/// of the game just before, its own source among the permanents phased in then (CR 603.10b), so `phases_out` says whether any
/// may phase out. One that triggers on a permanent phasing in is asked of the permanents phased in afterwards.
fn as_one_event(cx: &mut Cx, phases_out: bool, phase: impl FnOnce(&mut Cx) -> Vec<Event>) {
    let before = phases_out.then(|| (cx.s().battlefield().to_vec(), crate::settle::Then::now(cx)));
    let start = cx.g.log.len();
    let events = phase(cx);
    if events.is_empty() {
        return;
    }
    let before = before.as_ref().map(|(battlefield, then)| crate::settle::Before { battlefield, then, seen_by_all: &[] });
    crate::settle::collect_batch(cx, &events, before, start);
    // The completed board can satisfy a state trigger too (CR 603.8).
    cx.state_changed();
}

fn phase_out_event(cx: &mut Cx, permanents: &[ObjectId], until_leaves: Option<ObjectId>, tapped_as_it_returns: bool) -> Vec<Event> {
    if until_leaves.is_some_and(|by| !still_on_battlefield(cx.s(), by)) {
        return Vec::new();
    }
    let mut direct: Vec<ObjectId> = Vec::new();
    for &id in permanents {
        if live(cx.s(), id) && cx.s().obj(id).zone.is(ZoneKind::Battlefield) && !direct.contains(&id) && !crate::static_rules::cant_phase_out(&*cx, id) {
            direct.push(id);
        }
    }
    if direct.is_empty() {
        return Vec::new();
    }
    let indirect = attached_to_any(cx.s(), cx.s().battlefield(), &direct, |id, _| !crate::static_rules::cant_phase_out(&*cx, id));
    direct.retain(|id| !indirect.contains(id));
    let all: Vec<(ObjectId, bool)> = direct.iter().map(|&id| (id, false)).chain(indirect.iter().map(|&id| (id, true))).collect();
    // CR 608.2h, 702.26b,d,g: every source's information is captured against the same phased-in board, attachments
    // and effects included, before combat removal or a duration ending changes that board.
    let snapshots: Vec<_> = all.iter().map(|&(id, indirect)| (id, indirect, crate::ops::departure_known_of(cx, id))).collect();
    let leaving = |id: ObjectId| all.iter().any(|&(a, _)| a == id);
    let phasing: Vec<ObjectId> = all.iter().map(|&(id, _)| id).collect();
    crate::ops::remove_from_combat(cx, &phasing);
    // CR 702.26f: a "for as long as" duration that tracks one of them ends, as it can no longer see it (Teferi's Protection's
    // ruling on Mathas, Fiend Seeker): one about its counters or its being tapped. One about an effect's source remaining on
    // the battlefield ends once they have phased out, below.
    let tracks = |e: &ContinuousEffect| leaving(e.affected) && matches!(e.duration, Duration::WhileCounter(_) | Duration::WhileTapped);
    if cx.s().effects.iter().any(tracks) {
        let effects_before = cx.s().effects.len();
        cx.st().effects_retain(|e| !tracks(e));
        // An effect that ends changes the game with no event (CR 603.8).
        if cx.s().effects.len() < effects_before {
            cx.state_changed();
        }
    }
    // The same of a delayed ability that lasts for as long as one of them is on the battlefield.
    for at in (0..cx.s().delayed.len()).rev() {
        let d = cx.s().delayed[at];
        if d.when == DelayedWhen::WatchingOnBattlefield && leaving(d.watched()) {
            cx.st().delayed_remove(at);
        }
    }
    let mut events = Vec::with_capacity(all.len());
    for (id, indirect, snapshot) in snapshots {
        // CR 723.3c, 702.26f: the old prepare copy's "for as long as" exemption ends for good. The permanent keeps
        // the designation while phased out; phasing back in prepared creates a fresh copy, even before the next SBA.
        if cx.s().obj(id).prepared {
            crate::ops::expire_prepared_copies(cx, id);
        }
        let controller = cx.s().obj(id).controller;
        let last_known = cx.st().last_known_push(snapshot);
        let phased = if indirect {
            Phased { last_known, under: controller, indirect, until_leaves: None, until_visit_roll: 0, tapped_as_it_returns: false }
        } else {
            Phased { last_known, under: controller, indirect, until_leaves, until_visit_roll: 0, tapped_as_it_returns }
        };
        cx.st().zone_remove(Zone::BATTLEFIELD, id);
        cx.st().zone_push(Zone::PHASED_OUT, id);
        cx.st().update_obj(id, |o| {
            o.zone = Zone::PHASED_OUT;
            o.marks.phased = Some(phased);
        });
        let event = Event::PhasedOut { permanent: id, controller, indirect };
        cx.record(event);
        events.push(event);
    }
    // CR 702.26f: so does an effect "for as long as [its source] remains on the battlefield" whose source phased out, and
    // what it gave or took is settled at once (CR 611.2b, 613.1b): a permanent it gave control of goes back now.
    crate::ops::settle_at_once(cx);
    // CR 702.26f: so does a "for as long as you control" or "remains on the battlefield" permission about one of them, for good though it phase in.
    if cx.s().permissions.iter().any(|p| p.grant.expiry.tracked().is_some_and(leaving)) {
        cx.st().end_lapsed_permissions();
    }
    events
}

/// Phases in, all at once (CR 702.26c), each of `permanents` that phased out directly, and with each everything that phased
/// out indirectly with it (CR 702.26g), attached as it was. An Aura, Equipment or Fortification that phased out directly
/// phases in attached to what it was attached to only if that is still on the battlefield, or that player still in the
/// game; otherwise it phases in unattached, for the state-based actions to deal with (CR 702.26i, 704.5m, 704.5n). A
/// permanent goes back to whoever its control-changing effects now say controls it (CR 613.1b: the rulings on one that
/// expired while it was phased out).
fn phase_in(cx: &mut Cx, permanents: &[ObjectId]) -> Vec<Event> {
    let direct: Vec<ObjectId> = permanents
        .iter()
        .copied()
        .filter(|&id| {
            cx.s().obj(id).marks.phased.is_some_and(|p| !p.indirect)
                && cx.s().obj(id).zone.is(ZoneKind::PhasedOut)
                // "Permanents can't phase in" (CR 702.26a, 101.2): it stays phased out, and what phased out indirectly with it
                // stays with it, as it would were it phased in.
                && !crate::static_rules::phase_in_banned(&*cx, cx.cards(), id)
        })
        .collect();
    if direct.is_empty() {
        return Vec::new();
    }
    let list = cx.s().zone(Zone::PHASED_OUT).to_vec();
    let indirect = attached_to_any(cx.s(), &list, &direct, |_, o| o.marks.phased.is_some_and(|p| p.indirect));
    let all: Vec<ObjectId> = direct.iter().chain(indirect.iter()).copied().collect();
    for &id in &all {
        let tapped = cx.s().obj(id).marks.phased.is_some_and(|p| p.tapped_as_it_returns);
        cx.st().zone_remove(Zone::PHASED_OUT, id);
        cx.st().zone_push(Zone::BATTLEFIELD, id);
        cx.st().update_obj(id, |o| {
            o.zone = Zone::BATTLEFIELD;
            o.marks.phased = None;
            // Oubliette's "tap that creature as it phases in this way": it is tapped as it phases in, which is no
            // becoming tapped that an ability sees (the ruling).
            o.tapped |= tapped;
        });
    }
    for &id in &direct {
        let obj = cx.s().obj(id).clone();
        if let Some(host) = obj.attached_to
            && !(live(cx.s(), host) && cx.s().obj(host).zone.is(ZoneKind::Battlefield))
        {
            // "If a bestowed Aura phases in unattached, it ceases to be bestowed" (CR 702.103g).
            cx.st().update_obj(id, |o| (o.attached_to, o.bestowed) = (None, false));
        }
        if let Some(p) = obj.attached_player
            && !cx.s().in_game(p)
        {
            cx.st().update_obj(id, |o| o.attached_player = None);
        }
    }
    // Control is settled for every permanent: one that phased in may decide another's controller (an Aura that gives
    // control phasing in on its own, CR 702.26).
    crate::ops::settle_control(cx);
    let mut events = Vec::with_capacity(all.len());
    for &id in &all {
        // CR 723.3c: phasing in prepared creates a fresh copy; phase_out expired the old one.
        if cx.s().obj(id).prepared {
            crate::ops::prepared_copy(cx, id);
        }
        let event = Event::PhasedIn { permanent: id, together: !events.is_empty() };
        cx.record(event);
        events.push(event);
        // It is controlled again, maybe by a player who did not control it since it hid a card (CR 702.26b, 702.75a).
        crate::ops::hidden_shown_to_controller(cx, id);
    }
    events
}

/// The untap step's first turn-based action (CR 502.1, 702.26a, 703.4a): "before the active player untaps permanents, all
/// phased-in permanents with phasing that player controls phase out. Simultaneously, all phased-out permanents that had
/// phased out under that player's control phase in." The permanents that phase out are those that were phased in, with
/// phasing, as the step began, so one that phases in now does not phase out again. Every permanent that phased out directly
/// under the active player's control phases in, but not one phased out "until" an event (CR 610.4a). One that phased out
/// under a player who has since left the game phases in during the next untap step after that player's next turn would
/// have begun (CR 702.26n): the untap step of the first player still in the game after them in turn order, unless the
/// turn just ended was their own (they left during it, and their next turn is a round away).
pub fn untap_step(cx: &mut Cx, active: PlayerId) {
    let on_battlefield: Vec<ObjectId> = cx.s().battlefield().to_vec();
    let phasing: Vec<ObjectId> =
        on_battlefield.into_iter().filter(|&id| cx.s().obj(id).controller == active && cx.chars(id).has(Keyword::Phasing)).collect();
    let s = cx.s();
    let would_have_begun = |left: PlayerId| {
        !s.in_game(left)
            && s.turn_order_from(s.next_player(left)).next() == Some(active)
            && s.turn.number.saturating_sub(1) != s.player(left).turn_began
    };
    let due: Vec<ObjectId> = s
        .zone(Zone::PHASED_OUT)
        .iter()
        .copied()
        .filter(|&id| {
            s.obj(id).marks.phased.is_some_and(|p| !p.indirect && p.until_leaves.is_none() && p.until_visit_roll == 0 && (p.under == active || would_have_begun(p.under)))
        })
        .collect();
    // Phasing in and out are simultaneous turn-based actions (CR 502.1).
    phase_in_and_out(cx, &due, &phasing);
}

/// Phases `coming` in and `going` out simultaneously (CR 702.26b-c): both are what they were before anything moved, so nothing
/// that phases in here phases out again. What they trigger is looked for, and the state checked, once both are done. One of
/// `coming` that phased out indirectly phases in only with what it is attached to (CR 702.26g).
pub fn phase_in_and_out(cx: &mut Cx, coming: &[ObjectId], going: &[ObjectId]) {
    if coming.is_empty() && going.is_empty() {
        return;
    }
    cx.instruction(
        |cx| {
            as_one_event(cx, !going.is_empty(), |cx| {
                let mut events = phase_in(cx, coming);
                events.extend(phase_out_event(cx, going, None, false));
                events
            });
        },
        |_| true,
    );
}

/// CR 610.4: a permanent phased out "until [a permanent] leaves the battlefield" phases in, as a one-shot effect that
/// follows the event, once that permanent has left; Oubliette's ruling: "immediately after Oubliette leaves the
/// battlefield". Whether any did.
pub fn phase_in_returning(cx: &mut Cx) -> bool {
    let s = cx.s();
    if s.zone(Zone::PHASED_OUT).is_empty() {
        return false;
    }
    let due: Vec<ObjectId> = s
        .zone(Zone::PHASED_OUT)
        .iter()
        .copied()
        .filter(|&id| s.obj(id).marks.phased.and_then(|p| p.until_leaves).is_some_and(|by| !still_on_battlefield(s, by)))
        .collect();
    if due.is_empty() {
        return false;
    }
    // The returned board can make a state trigger true during an ongoing resolution, before its next instruction changes
    // that board again (CR 603.8, 610.4).
    as_one_event(cx, false, |cx| phase_in(cx, &due));
    true
}

/// Phases `permanent` out, with what is attached to it, until `player` rolls a 3 or less while rolling to visit their
/// Attractions (CR 610.4).
pub fn phase_out_until_visit_roll(cx: &mut Cx, permanent: ObjectId, player: PlayerId) {
    if !(live(cx.s(), permanent) && cx.s().obj(permanent).zone.is(ZoneKind::Battlefield)) {
        return;
    }
    phase_out(cx, &[permanent], None, false);
    if let Some(phased) = cx.s().obj(permanent).marks.phased {
        cx.st().update_obj(permanent, |o| o.marks.phased = Some(Phased { until_visit_roll: 1 << player.0, ..phased }));
    }
}

/// `player` rolled a 3 or less to visit their Attractions: what phased out until then phases in, all at once (CR 610.4,
/// 610.4d).
pub fn phase_in_on_visit_roll(cx: &mut Cx, player: PlayerId) {
    let s = cx.s();
    let due: Vec<ObjectId> =
        s.zone(Zone::PHASED_OUT).iter().copied().filter(|&id| s.obj(id).marks.phased.is_some_and(|p| p.until_visit_roll == 1 << player.0)).collect();
    if !due.is_empty() {
        as_one_event(cx, false, |cx| phase_in(cx, &due));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Game;

    static BEAR: CardDef = CardDef {
        name: "Phasing Test Bear",
        types: TypeSet::of(&[CardType::Creature]),
        power: Some(2),
        toughness: Some(2),
        ..CardDef::BLANK
    };
    static AURA: CardDef = CardDef { name: "Phasing Test Aura", types: TypeSet::of(&[CardType::Enchantment]), ..CardDef::BLANK };
    static WARDEN: CardDef = CardDef { name: "Phasing Test Warden", types: TypeSet::of(&[CardType::Enchantment]), ..CardDef::BLANK };

    /// A game with player 0's Bear, an Aura of player 1's attached to it, and player 0's Warden, all on the battlefield.
    fn game() -> (Game, ObjectId, ObjectId, ObjectId) {
        let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&BEAR, &AURA, &WARDEN])));
        let mut game = Game::new(table, &crate::Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
        let put = |game: &mut Game, def: &'static CardDef, p: u8| {
            let id = game.state.push_obj(Obj::new(table.id_of(def), PlayerId(p), Zone::BATTLEFIELD));
            game.state.zone_push(Zone::BATTLEFIELD, id);
            id
        };
        let bear = put(&mut game, &BEAR, 0);
        let aura = put(&mut game, &AURA, 1);
        let warden = put(&mut game, &WARDEN, 0);
        game.state.update_obj(aura, |o| o.attached_to = Some(bear));
        (game, bear, aura, warden)
    }

    fn cx(game: &mut Game) -> Cx<'_> {
        Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
    }

    static PHASER: CardDef = CardDef { name: "Phasing Test Phaser", keywords: Keywords::of(&[Keyword::Phasing]), ..BEAR };

    // A minimal core regression for the checkpoint; the separate printed-card Jihad/Oubliette scenario is the rules witness.
    fn two_phasers(q: &dyn Query, _: &Asker) -> bool {
        q.state().battlefield().iter().filter(|&&id| q.chars(id).has(Keyword::Phasing)).count() == 2
    }
    fn nothing(_: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> { Ok(()) }
    static WATCH: CardDef = CardDef { name: "Phasing Checkpoint Watch", abilities: &[state_triggered(two_phasers, nothing, "When two creatures have phasing, do nothing.")], ..CardDef::BLANK };

    #[test]
    fn phase_in_and_phase_out_in_one_untap_step_are_checked_together() {
        let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&PHASER, &WATCH])));
        let mut game = Game::new(table, &crate::Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
        let mut put = |def: &'static CardDef| { let id = game.state.push_obj(Obj::new(table.id_of(def), PlayerId(0), Zone::BATTLEFIELD)); game.state.zone_push(Zone::BATTLEFIELD, id); id };
        let first = put(&PHASER); let second = put(&PHASER); put(&WATCH);
        let mut cx = cx(&mut game);
        phase_out(&mut cx, &[first], None, false);
        assert!(cx.s().triggers.is_empty());
        untap_step(&mut cx, PlayerId(0));
        assert!(cx.s().obj(first).zone.is(ZoneKind::Battlefield));
        assert!(cx.s().obj(second).zone.is(ZoneKind::PhasedOut));
        assert!(cx.s().triggers.is_empty(), "the temporary two-phaser board is not a game state");
    }

    #[test]
    fn a_player_can_have_creatures_phase_in_and_out_at_once_outside_the_untap_step() {
        let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&PHASER, &WATCH])));
        let mut game = Game::new(table, &crate::Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
        let mut put = |def: &'static CardDef, p: u8| { let id = game.state.push_obj(Obj::new(table.id_of(def), PlayerId(p), Zone::BATTLEFIELD)); game.state.zone_push(Zone::BATTLEFIELD, id); id };
        let (first, second) = (put(&PHASER, 0), put(&PHASER, 1)); put(&WATCH, 0);
        let mut cx = cx(&mut game);
        phase_out(&mut cx, &[first], None, false);
        phase_in_and_out(&mut cx, &[first], &[second]);
        assert!(cx.s().obj(first).zone.is(ZoneKind::Battlefield));
        assert!(cx.s().obj(second).zone.is(ZoneKind::PhasedOut));
        assert!(cx.s().triggers.is_empty(), "the two are never on the battlefield together");
    }

    /// CR 702.26h: an Aura that would phase out both by itself and with its creature phases out only with it, so it is back as soon
    /// as the creature is, whatever brings the creature alone back.
    #[test]
    fn what_would_phase_out_both_ways_phases_out_and_in_with_what_it_is_attached_to() {
        let (mut game, bear, aura, warden) = game();
        let mut cx = cx(&mut game);
        phase_out(&mut cx, &[aura, bear, warden], None, false);
        let indirect = |cx: &Cx, id: ObjectId| cx.s().obj(id).marks.phased.map(|p| p.indirect);
        assert_eq!([bear, aura, warden].map(|id| indirect(&cx, id)), [Some(false), Some(true), Some(false)]);
        phase_in_and_out(&mut cx, &[bear], &[]);
        assert!([bear, aura].iter().all(|&id| cx.s().obj(id).zone.is(ZoneKind::Battlefield)));
        assert_eq!(cx.s().obj(aura).attached_to, Some(bear));
        assert!(cx.s().obj(warden).zone.is(ZoneKind::PhasedOut));
    }

    fn unbuffed_phaser_is_present(q: &dyn Query, _: &Asker) -> bool {
        q.state().battlefield().iter().any(|&id| { let c = q.chars(id); c.has(Keyword::Phasing) && c.power == Some(2) })
    }
    static WATCH_EXPIRY: CardDef = CardDef { name: "Phasing Expiry Watch", abilities: &[state_triggered(unbuffed_phaser_is_present, nothing, "When an unbuffed phaser is present, do nothing.")], ..CardDef::BLANK };

    #[test]
    fn expiring_effect_is_not_observed_before_the_permanent_phases_out() {
        let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&PHASER, &WATCH_EXPIRY])));
        let mut game = Game::new(table, &crate::Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
        let phaser = game.state.push_obj(Obj::new(table.id_of(&PHASER), PlayerId(0), Zone::BATTLEFIELD));
        game.state.zone_push(Zone::BATTLEFIELD, phaser);
        let watcher = game.state.push_obj(Obj::new(table.id_of(&WATCH_EXPIRY), PlayerId(0), Zone::BATTLEFIELD));
        game.state.zone_push(Zone::BATTLEFIELD, watcher);
        game.state.update_obj(phaser, |o| o.tapped = true);
        let timestamp = game.state.timestamp();
        game.state.effect_push(ContinuousEffect { source: phaser, controller: PlayerId(0), timestamp,
            affected: phaser, kind: EffectKind::Pump(1, 1), duration: Duration::WhileTapped, words: Words::NONE });
        let mut cx = cx(&mut game);
        phase_out(&mut cx, &[phaser], None, false);
        assert!(cx.s().triggers.is_empty(), "a state true only before the phasing move must not trigger");
    }

    #[test]
    fn phasing_out_with_an_expiring_effect_is_one_instruction() {
        let (mut game, bear, _, _) = game();
        game.verify = true;
        game.state.update_obj(bear, |o| o.tapped = true);
        let timestamp = game.state.timestamp();
        game.state.effect_push(ContinuousEffect { source: bear, controller: PlayerId(0), timestamp,
            affected: bear, kind: EffectKind::Pump(1, 1), duration: Duration::WhileTapped, words: Words::NONE });
        game.check = crate::StateCheck { depth: 1, resolving: Some(bear), ..crate::StateCheck::NONE };
        let mut cx = cx(&mut game);
        phase_out(&mut cx, &[bear], None, false);
        assert!(cx.s().obj(bear).zone.is(ZoneKind::PhasedOut));
        assert!(cx.g.check.due, "the completed phasing instruction needs a state check");
    }

    #[test]
    fn returning_during_resolution_marks_the_new_board_for_a_sentence_check() {
        let (mut game, bear, _, warden) = game();
        let mut cx = cx(&mut game);
        phase_out(&mut cx, &[bear], Some(warden), false);
        crate::ops::move_to(&mut cx, warden, Zone::graveyard(PlayerId(0)));
        cx.g.check = crate::StateCheck { depth: 1, resolving: Some(warden), ..crate::StateCheck::NONE };
        assert!(phase_in_returning(&mut cx));
        assert!(cx.g.check.due, "the returned board must be checked at the instruction boundary");
        cantrip_api::Game::end_sentence(&mut cx);
        assert!(!cx.g.check.due);
    }

    /// CR 702.26a: a phased-in permanent with phasing phases out in its controller's untap step, phases in in the next, and
    /// does not phase out again as it phases in; another player's untap step does nothing to it. Its Aura goes with it
    /// (CR 702.26g).
    #[test]
    fn a_permanent_with_phasing_phases_out_and_in_in_its_controllers_untap_steps_only() {
        let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&PHASER, &AURA])));
        let mut game = Game::new(table, &crate::Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
        let mut put = |def: &'static CardDef, p: u8| {
            let id = game.state.push_obj(Obj::new(table.id_of(def), PlayerId(p), Zone::BATTLEFIELD));
            game.state.zone_push(Zone::BATTLEFIELD, id);
            id
        };
        let phaser = put(&PHASER, 0);
        let aura = put(&AURA, 1);
        game.state.update_obj(aura, |o| o.attached_to = Some(phaser));
        let mut cx = cx(&mut game);
        untap_step(&mut cx, PlayerId(1));
        assert_eq!(cx.s().battlefield(), &[phaser, aura]);
        untap_step(&mut cx, PlayerId(0));
        assert!(cx.s().battlefield().is_empty());
        assert_eq!(cx.s().zone(Zone::PHASED_OUT), &[phaser, aura]);
        assert_eq!(cx.s().obj(aura).marks.phased.map(|p| p.indirect), Some(true));
        untap_step(&mut cx, PlayerId(1));
        assert_eq!(cx.s().zone(Zone::PHASED_OUT), &[phaser, aura]);
        untap_step(&mut cx, PlayerId(0));
        assert_eq!(cx.s().battlefield(), &[phaser, aura]);
        assert!(cx.s().zone(Zone::PHASED_OUT).is_empty());
        assert_eq!(cx.s().obj(aura).attached_to, Some(phaser));
        untap_step(&mut cx, PlayerId(0));
        assert_eq!(cx.s().zone(Zone::PHASED_OUT), &[phaser, aura]);
    }

    fn on_phasing(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
        match event {
            Event::PhasedOut { permanent, .. } if *permanent == source => Some(Fired { subject: Target::None, data: [1, 0] }),
            Event::PhasedIn { permanent, .. } if *permanent == source => Some(Fired { subject: Target::None, data: [2, 0] }),
            // Any other permanent, in or out, that the watcher is phased in to see.
            Event::PhasedOut { permanent, .. } | Event::PhasedIn { permanent, .. } if q.obj(source).attached_to.is_none() => Fired::about(Target::Object(*permanent)),
            _ => None,
        }
    }
    const PHASING: Trigger = when(EventMask(EventMask::PHASED_OUT.0 | EventMask::PHASED_IN.0), on_phasing);
    static LISTENER: CardDef = CardDef { name: "Phasing Test Listener", abilities: &[triggered(PHASING, nothing, "Whenever a permanent phases, do nothing.")], ..PHASER };
    static LISTENING_AURA: CardDef = CardDef { name: "Phasing Test Listening Aura", abilities: &[triggered(PHASING, nothing, "Whenever a permanent phases, do nothing.")], ..AURA };

    fn board(defs: &[&'static CardDef]) -> (Game, Vec<ObjectId>) {
        let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&BEAR, &PHASER, &AURA, &LISTENER, &LISTENING_AURA, &WARDEN])));
        let mut game = Game::new(table, &crate::Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
        let ids = defs
            .iter()
            .map(|def| {
                let id = game.state.push_obj(Obj::new(table.id_of(def), PlayerId(0), Zone::BATTLEFIELD));
                game.state.zone_push(Zone::BATTLEFIELD, id);
                id
            })
            .collect();
        (game, ids)
    }

    /// The triggers waiting, each as its source, whom it is about and what it saw, taken off the list.
    fn waiting(cx: &mut Cx) -> Vec<(ObjectId, Target, u32)> {
        let mut found: Vec<_> = cx.s().triggers.iter().map(|t| (t.source, t.subject, t.data[0])).collect();
        cx.st().triggers.clear();
        found.sort_by_key(|&(source, subject, seen)| (source, subject.object(), seen));
        found
    }

    /// CR 702.26, 603.10b: phasing out triggers the permanent's own ability, looking back, though it is no longer there; so does
    /// phasing in, and phasing out by an effect.
    #[test]
    fn a_permanent_sees_itself_phase_out_and_phase_in() {
        let (mut game, ids) = board(&[&LISTENER]);
        let me = ids[0];
        let mut cx = cx(&mut game);
        untap_step(&mut cx, PlayerId(0));
        assert!(cx.s().obj(me).zone.is(ZoneKind::PhasedOut));
        assert_eq!(waiting(&mut cx), [(me, Target::None, 1)]);
        untap_step(&mut cx, PlayerId(1));
        assert_eq!(waiting(&mut cx), []);
        untap_step(&mut cx, PlayerId(0));
        assert_eq!(waiting(&mut cx), [(me, Target::None, 2)]);
        phase_out(&mut cx, &[me], None, false);
        assert_eq!(waiting(&mut cx), [(me, Target::None, 1)]);
    }

    /// CR 603.10b, 502.1: of permanents phasing at once, one that phases out sees each other one that does, and one that phases in
    /// sees those that phase in with it; the one phased out before is not asked about what phases out, nor the one that goes
    /// about what comes.
    #[test]
    fn permanents_that_phase_together_see_each_other() {
        let (mut game, ids) = board(&[&LISTENER, &BEAR, &LISTENER]);
        let (first, bear, second) = (ids[0], ids[1], ids[2]);
        let about = Target::Object;
        let mut cx = cx(&mut game);
        phase_out(&mut cx, &[first, bear], None, false);
        assert_eq!(waiting(&mut cx), [(first, Target::None, 1), (first, about(bear), 0), (second, about(first), 0), (second, about(bear), 0)]);
        untap_step(&mut cx, PlayerId(0));
        assert!(cx.s().obj(second).zone.is(ZoneKind::PhasedOut));
        assert_eq!(waiting(&mut cx), [(first, Target::None, 2), (first, about(bear), 0), (second, Target::None, 1)]);
    }

    /// CR 702.26g: what phases out indirectly phases out, and phases in with what it is attached to.
    #[test]
    fn an_aura_sees_itself_phase_with_its_creature() {
        let (mut game, ids) = board(&[&BEAR, &LISTENING_AURA]);
        let (bear, aura) = (ids[0], ids[1]);
        game.state.update_obj(aura, |o| o.attached_to = Some(bear));
        let mut cx = cx(&mut game);
        phase_out(&mut cx, &[bear], None, false);
        assert_eq!(waiting(&mut cx), [(aura, Target::None, 1)]);
        untap_step(&mut cx, PlayerId(0));
        assert_eq!(waiting(&mut cx), [(aura, Target::None, 2)]);
    }

    /// CR 610.4: phasing in as the other permanent leaves is phasing in too.
    #[test]
    fn a_permanent_returning_as_another_leaves_sees_itself_phase_in() {
        let (mut game, ids) = board(&[&LISTENER, &WARDEN]);
        let (me, warden) = (ids[0], ids[1]);
        let mut cx = cx(&mut game);
        phase_out(&mut cx, &[me], Some(warden), false);
        assert_eq!(waiting(&mut cx), [(me, Target::None, 1)]);
        crate::ops::move_to(&mut cx, warden, Zone::graveyard(PlayerId(0)));
        assert!(phase_in_returning(&mut cx));
        assert_eq!(waiting(&mut cx), [(me, Target::None, 2)]);
    }

    fn banned(game: &mut Game, id: ObjectId) {
        let timestamp = game.state.timestamp();
        game.state.effect_push(ContinuousEffect { source: id, controller: PlayerId(0), timestamp,
            affected: id, kind: EffectKind::CantPhaseOut, duration: Duration::EndOfTurn, words: Words::NONE });
    }

    /// CR 101.2: one that can't phase out stays in its controller's untap step and against an effect, and triggers nothing; what
    /// would go with it stays too, and another permanent still goes. Once the effect has ended it phases out again.
    #[test]
    fn a_permanent_that_cant_phase_out_stays_until_the_effect_ends() {
        let (mut game, ids) = board(&[&LISTENER, &AURA, &BEAR]);
        let (me, aura, bear) = (ids[0], ids[1], ids[2]);
        game.state.update_obj(aura, |o| o.attached_to = Some(me));
        banned(&mut game, me);
        let mut cx = cx(&mut game);
        untap_step(&mut cx, PlayerId(0));
        assert_eq!(cx.s().battlefield(), &[me, aura, bear]);
        assert_eq!(waiting(&mut cx), []);
        phase_out(&mut cx, &[me, bear], None, false);
        assert_eq!(cx.s().battlefield(), &[me, aura]);
        assert_eq!(cx.s().zone(Zone::PHASED_OUT), &[bear]);
        cx.st().effects_retain(|_| false);
        untap_step(&mut cx, PlayerId(0));
        assert_eq!(cx.s().zone(Zone::PHASED_OUT), &[me, aura]);
    }

    /// CR 101.2, 702.26g: nor does one phase out indirectly.
    #[test]
    fn an_aura_that_cant_phase_out_stays_as_its_creature_goes() {
        let (mut game, ids) = board(&[&BEAR, &AURA]);
        let (bear, aura) = (ids[0], ids[1]);
        game.state.update_obj(aura, |o| o.attached_to = Some(bear));
        banned(&mut game, aura);
        let mut cx = cx(&mut game);
        phase_out(&mut cx, &[bear], None, false);
        assert_eq!(cx.s().battlefield(), &[aura]);
        assert_eq!(cx.s().zone(Zone::PHASED_OUT), &[bear]);
    }

    #[test]
    fn a_permanent_phases_out_with_its_aura_and_both_phase_in_in_its_controllers_untap_step() {
        let (mut game, bear, aura, warden) = game();
        let mut cx = cx(&mut game);
        phase_out(&mut cx, &[bear], None, false);
        let s = cx.s();
        assert_eq!(s.battlefield(), &[warden]);
        assert_eq!(s.zone(Zone::PHASED_OUT), &[bear, aura]);
        // The same objects, the Aura still attached (CR 702.26d, 702.26g); it phased out indirectly, under its own controller.
        assert!(live(s, bear) && live(s, aura));
        assert_eq!(s.obj(aura).attached_to, Some(bear));
        assert_eq!(s.obj(aura).marks.phased.map(|p| (p.indirect, p.under)), Some((true, PlayerId(1))));
        assert_eq!(s.obj(bear).marks.phased.map(|p| (p.indirect, p.under)), Some((false, PlayerId(0))));
        // Not the Bear's controller's untap step: nothing phases in, the indirect Aura's controller's no more than another's.
        untap_step(&mut cx, PlayerId(1));
        assert_eq!(cx.s().zone(Zone::PHASED_OUT).len(), 2);
        untap_step(&mut cx, PlayerId(0));
        let s = cx.s();
        assert!(s.zone(Zone::PHASED_OUT).is_empty());
        assert_eq!(s.battlefield(), &[warden, bear, aura]);
        assert_eq!(s.obj(aura).attached_to, Some(bear));
        assert!(s.obj(bear).marks.phased.is_none() && s.obj(aura).marks.phased.is_none());
        assert!(s.obj(bear).zone.is(ZoneKind::Battlefield));
    }

    #[test]
    fn a_permanent_phased_out_until_another_leaves_phases_in_tapped_only_once_that_one_has_left() {
        let (mut game, bear, aura, warden) = game();
        let mut cx = cx(&mut game);
        phase_out(&mut cx, &[bear], Some(warden), true);
        // CR 610.4a: not in an untap step.
        untap_step(&mut cx, PlayerId(0));
        assert!(!phase_in_returning(&mut cx));
        assert_eq!(cx.s().zone(Zone::PHASED_OUT), &[bear, aura]);
        // The Warden phasing out is no leaving (CR 702.26d).
        phase_out(&mut cx, &[warden], None, false);
        assert!(!phase_in_returning(&mut cx));
        untap_step(&mut cx, PlayerId(0));
        crate::ops::move_to(&mut cx, warden, Zone::graveyard(PlayerId(0)));
        assert!(phase_in_returning(&mut cx));
        let s = cx.s();
        assert_eq!(s.battlefield(), &[bear, aura]);
        assert!(s.obj(bear).tapped && !s.obj(aura).tapped);
    }

    /// CR 702.26a, 101.2: `EffectKind::CantPhaseIn` keeps the permanent it names phased out in its controller's untap step, with its
    /// Aura, while another phases in; and "for as long as you control" its source, it ends as that player loses the source.
    #[test]
    fn a_permanent_that_cant_phase_in_stays_out_with_its_aura_until_the_effect_ends() {
        let (mut game, bear, aura, warden) = game();
        let other = game.state.push_obj(Obj::new(game.cards.id_of(&BEAR), PlayerId(0), Zone::BATTLEFIELD));
        game.state.zone_push(Zone::BATTLEFIELD, other);
        let mut cx = cx(&mut game);
        cantrip_api::Game::add_effect(&mut cx, warden, bear, EffectKind::CantPhaseIn, Duration::WhileSourceControlled);
        phase_out(&mut cx, &[bear, other], None, false);
        untap_step(&mut cx, PlayerId(0));
        assert_eq!(cx.s().battlefield(), &[warden, other]);
        assert_eq!(cx.s().zone(Zone::PHASED_OUT), &[bear, aura]);
        crate::ops::move_to(&mut cx, warden, Zone::graveyard(PlayerId(0)));
        assert_eq!(cx.s().zone(Zone::PHASED_OUT), &[bear, aura], "the end of the effect phases nothing in by itself");
        untap_step(&mut cx, PlayerId(0));
        assert_eq!(cx.s().battlefield(), &[other, bear, aura]);
    }

    #[test]
    fn a_phased_out_permanent_is_moved_by_nothing() {
        let (mut game, bear, aura, _) = game();
        let mut cx = cx(&mut game);
        phase_out(&mut cx, &[bear], None, false);
        // CR 702.26b: "Return it to your hand" from an ability that remembered it does nothing.
        assert!(crate::ops::return_to_hand(&mut cx, &[bear]).is_empty());
        assert!(crate::ops::exile_all(&mut cx, &[aura]).is_empty());
        assert_eq!(cx.s().zone(Zone::PHASED_OUT), &[bear, aura]);
        assert!(live(cx.s(), bear) && live(cx.s(), aura));
    }

    #[test]
    fn nothing_phases_out_until_a_permanent_that_has_already_left() {
        let (mut game, bear, _, warden) = game();
        let mut cx = cx(&mut game);
        crate::ops::move_to(&mut cx, warden, Zone::graveyard(PlayerId(0)));
        phase_out(&mut cx, &[bear], Some(warden), true);
        assert!(cx.s().zone(Zone::PHASED_OUT).is_empty());
        assert!(!cx.s().obj(bear).tapped);
    }

    /// CR 610.4, 702.26b: several phase out at once until one permanent leaves, and those that did are named - not one phased out
    /// already, nor one that can't phase out - and all phase in once it has left, that other one in its untap step.
    #[test]
    fn several_phase_out_until_a_permanent_leaves_and_are_counted() {
        let (mut game, ids) = board(&[&BEAR, &BEAR, &BEAR, &BEAR, &WARDEN]);
        let (one, two, out, stays, warden) = (ids[0], ids[1], ids[2], ids[3], ids[4]);
        banned(&mut game, stays);
        let mut cx = cx(&mut game);
        phase_out(&mut cx, &[out], None, false);
        assert_eq!(phase_out_all_until_leaves(&mut cx, &[one, two, out, stays], warden), [one, two]);
        assert_eq!(cx.s().battlefield(), &[stays, warden]);
        untap_step(&mut cx, PlayerId(0));
        assert_eq!(cx.s().battlefield(), &[stays, warden, out]);
        crate::ops::move_to(&mut cx, warden, Zone::graveyard(PlayerId(0)));
        assert_eq!(phase_out_all_until_leaves(&mut cx, &[stays, out], warden), [], "nothing phases out until what has left leaves");
        assert!(phase_in_returning(&mut cx));
        assert_eq!(cx.s().battlefield(), &[stays, out, one, two]);
    }

    /// CR 610.4, 702.26d: a permanent that phases out itself with those it holds has not left the battlefield, and its own phasing
    /// in is what it waits for, so none of them phases in: Out of Time as a creature (its ruling of 2021-06-18).
    #[test]
    fn a_permanent_that_phases_out_with_those_it_holds_keeps_them_and_itself_out() {
        let (mut game, ids) = board(&[&BEAR, &WARDEN]);
        let (bear, warden) = (ids[0], ids[1]);
        let mut cx = cx(&mut game);
        assert_eq!(phase_out_all_until_leaves(&mut cx, &[bear, warden], warden), [bear, warden]);
        assert!(!phase_in_returning(&mut cx));
        untap_step(&mut cx, PlayerId(0));
        assert!(cx.s().battlefield().is_empty());
        assert_eq!(cx.s().zone(Zone::PHASED_OUT), &[bear, warden]);
    }

    #[test]
    fn an_aura_that_phased_out_alone_phases_in_unattached_once_its_creature_is_gone() {
        let (mut game, bear, aura, _) = game();
        let mut cx = cx(&mut game);
        phase_out(&mut cx, &[aura], None, false);
        assert_eq!(cx.s().obj(aura).marks.phased.map(|p| p.indirect), Some(false));
        crate::ops::move_to(&mut cx, bear, Zone::graveyard(PlayerId(0)));
        untap_step(&mut cx, PlayerId(1));
        let s = cx.s();
        assert!(s.obj(aura).zone.is(ZoneKind::Battlefield));
        assert_eq!(s.obj(aura).attached_to, None);
    }

    /// A game of three: player 0's turn `number`, player 2 (who leaves) last began a turn on `began`. Player 2 controls two
    /// of player 0's Bears, one by a control-changing effect and one with none, and both have phased out under player 2.
    fn three_players(number: u32, active: PlayerId, began: u32) -> (Game, ObjectId, ObjectId) {
        let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&BEAR])));
        let mut game = Game::new(table, &crate::Setup { decks: vec![Vec::new(), Vec::new(), Vec::new()], ..Default::default() });
        let put = |game: &mut Game| {
            let id = game.state.push_obj(Obj::new(table.id_of(&BEAR), PlayerId(0), Zone::BATTLEFIELD));
            game.state.zone_push(Zone::BATTLEFIELD, id);
            id
        };
        let stolen = put(&mut game);
        let kept = put(&mut game);
        game.state.update_obj(kept, |o| o.controller = PlayerId(2));
        game.state.update_turn(|t| {
            t.number = number;
            t.active = active;
        });
        game.state.update_player(PlayerId(2), |p| p.turn_began = began);
        let mut cx = cx(&mut game);
        cantrip_api::Game::add_effect(&mut cx, stolen, stolen, EffectKind::Control(PlayerId(2)), Duration::Indefinite);
        assert_eq!(cx.s().obj(stolen).controller, PlayerId(2));
        phase_out(&mut cx, &[stolen, kept], None, false);
        (game, stolen, kept)
    }

    fn untap_step_of(game: &mut Game, number: u32, active: PlayerId) {
        game.state.update_turn(|t| {
            t.number = number;
            t.active = active;
        });
        untap_step(&mut cx(game), active);
    }

    /// CR 800.4a, 702.26n: player 2 leaves during player 1's turn 5. The Bear they controlled with no effect is exiled though
    /// phased out; the one an effect gave them goes back to player 0 and phases in during the next untap step after player
    /// 2's next turn would have begun: player 0's, turn 7.
    #[test]
    fn a_permanent_phased_out_under_a_player_who_left_phases_in_after_their_next_turn_would_have_begun() {
        let (mut game, stolen, kept) = three_players(5, PlayerId(1), 3);
        game.state.update_player(PlayerId(2), |p| p.lost = true);
        crate::ops::leave_game(&mut cx(&mut game), &[PlayerId(2)], None);
        assert!(game.state.zone(Zone::exile(PlayerId(0))).len() == 1 && !game.state.zone(Zone::PHASED_OUT).contains(&kept));
        assert_eq!(game.state.zone(Zone::PHASED_OUT), &[stolen]);
        assert_eq!(game.state.obj(stolen).controller, PlayerId(0));
        untap_step_of(&mut game, 6, PlayerId(1));
        assert_eq!(game.state.zone(Zone::PHASED_OUT), &[stolen]);
        untap_step_of(&mut game, 7, PlayerId(0));
        assert!(game.state.zone(Zone::PHASED_OUT).is_empty());
        assert!(game.state.battlefield().contains(&stolen));
        assert_eq!(game.state.obj(stolen).controller, PlayerId(0));
    }

    /// Player 2 leaves during their own turn 6: their next turn would have begun a round later, so the Bear is still phased
    /// out after player 0's untap step on turn 7 and phases in on turn 10.
    #[test]
    fn a_player_who_left_during_their_own_turn_has_their_next_turn_a_round_later() {
        let (mut game, stolen, _) = three_players(6, PlayerId(2), 6);
        game.state.update_player(PlayerId(2), |p| p.lost = true);
        crate::ops::leave_game(&mut cx(&mut game), &[PlayerId(2)], None);
        untap_step_of(&mut game, 7, PlayerId(0));
        assert_eq!(game.state.zone(Zone::PHASED_OUT), &[stolen]);
        untap_step_of(&mut game, 10, PlayerId(0));
        assert!(game.state.zone(Zone::PHASED_OUT).is_empty());
    }

    /// CR 610.4, 702.26n, 800.4a: held until another permanent leaves, one that player 2 controlled when they left the
    /// game is exiled, and one an effect gave them is player 0's again, still held through the untap step after their next turn
    /// would have begun. Once the permanent that holds it leaves, it phases in, and the one that left does not come back.
    #[test]
    fn a_permanent_held_under_a_player_who_left_waits_for_the_one_that_holds_it() {
        let (mut game, stolen, kept) = three_players(5, PlayerId(1), 3);
        untap_step_of(&mut game, 6, PlayerId(2));
        let warden = game.state.push_obj(Obj::new(game.state.obj(stolen).card, PlayerId(0), Zone::BATTLEFIELD));
        game.state.zone_push(Zone::BATTLEFIELD, warden);
        assert_eq!(phase_out_all_until_leaves(&mut cx(&mut game), &[stolen, kept], warden), [stolen, kept]);
        game.state.update_player(PlayerId(2), |p| p.lost = true);
        crate::ops::leave_game(&mut cx(&mut game), &[PlayerId(2)], None);
        assert_eq!(game.state.zone(Zone::PHASED_OUT), &[stolen]);
        untap_step_of(&mut game, 7, PlayerId(0));
        untap_step_of(&mut game, 10, PlayerId(0));
        assert_eq!(game.state.zone(Zone::PHASED_OUT), &[stolen]);
        let mut cx = cx(&mut game);
        crate::ops::move_to(&mut cx, warden, Zone::graveyard(PlayerId(0)));
        assert!(phase_in_returning(&mut cx));
        assert_eq!(cx.s().battlefield(), &[stolen]);
        assert_eq!(cx.s().obj(stolen).controller, PlayerId(0));
    }

    static JUMP: CardDef = CardDef { name: "Phasing Test Jump", types: TypeSet::of(&[CardType::Instant]), has_cost: true, ..CardDef::BLANK };
    static AVIATOR: CardDef = CardDef { prepare: Some(&JUMP), name: "Phasing Test Aviator", ..BEAR };

    /// CR 723.3c, 702.26f: phasing out ends the old copy's exemption permanently, and phasing in prepared creates a new
    /// copy, whether state-based actions have ended the old one yet or not. Only the new one can be cast, and an unrelated
    /// permanent's prepare copy keeps its own exemption and permission.
    #[test]
    fn a_prepared_permanent_phasing_in_gets_a_fresh_copy_and_never_revives_its_old_copy() {
        for settle_while_phased_out in [false, true] {
            let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&AVIATOR, &JUMP])));
            let mut game = Game::new(table, &crate::Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
            let mut permanents = Vec::new();
            for _ in 0..2 {
                let id = game.state.push_obj(Obj::new(table.id_of(&AVIATOR), PlayerId(0), Zone::BATTLEFIELD));
                game.state.zone_push(Zone::BATTLEFIELD, id);
                crate::ops::become_prepared(&mut cx(&mut game), id);
                permanents.push(id);
            }
            let [aviator, other] = permanents[..] else { unreachable!() };
            let mut cx = cx(&mut game);
            let can_cast = |cx: &mut Cx, copy| {
                crate::actions::priority_options(cx, PlayerId(0)).iter().any(|o| o.kind == ActionKind::CastSpell && o.source == Some(copy))
            };
            let old_copy = cx.s().zone(Zone::exile(PlayerId(0)))[0];
            let other_copy = cx.s().zone(Zone::exile(PlayerId(0)))[1];
            assert!(can_cast(&mut cx, old_copy) && can_cast(&mut cx, other_copy));
            phase_out(&mut cx, &[aviator], None, false);
            assert!(cx.s().obj(aviator).prepared && cx.s().obj(old_copy).prepared_from.is_none());
            assert!(live(cx.s(), old_copy) && !can_cast(&mut cx, old_copy));
            assert!(cx.s().obj(other_copy).prepared_from == Some(other) && can_cast(&mut cx, other_copy));
            if settle_while_phased_out {
                crate::settle::state_based_actions_alone(&mut cx).expect("no choices");
                assert!(!live(cx.s(), old_copy));
            }
            untap_step(&mut cx, PlayerId(0));
            assert!(cx.s().battlefield().contains(&aviator) && cx.s().obj(aviator).prepared);
            let new_copy = *cx.s().zone(Zone::exile(PlayerId(0))).last().expect("a new prepare copy");
            assert_ne!(new_copy, old_copy);
            assert_eq!(cx.s().obj(new_copy).prepared_from, Some(aviator));
            assert!(can_cast(&mut cx, new_copy));
            assert!(!can_cast(&mut cx, old_copy));
            crate::settle::state_based_actions_alone(&mut cx).expect("no choices");
            assert!(!live(cx.s(), old_copy));
            assert_eq!(cx.s().zone(Zone::exile(PlayerId(0))), &[other_copy, new_copy]);
            assert!(cx.s().obj(other).prepared && cx.s().obj(other_copy).prepared_from == Some(other));
        }
    }

    fn creature(_: &dyn LayerQuery, _: ObjectId, _: ObjectId, c: &Chars) -> bool { c.is(CardType::Creature) }
    fn lifelink(_: &dyn LayerQuery, _: ObjectId, c: &mut Chars) { c.keywords = c.keywords.with(Keyword::Lifelink); }
    static LORD: CardDef = CardDef {
        name: "Phasing Source Test Lord", types: TypeSet::of(&[CardType::Creature]), power: Some(2), toughness: Some(2),
        statics: &[static_ability(Layer::Ability, creature, lifelink, "Creatures have lifelink.")], ..CardDef::BLANK
    };

    #[test]
    fn simultaneous_phase_out_keeps_granted_source_information_not_projected_values() {
        let table = Box::leak(Box::new(CardTable::new([&BEAR, &LORD])));
        let mut game = Game::new(table, &crate::Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
        let put = |g: &mut Game, def| {
            let id = g.state.push_obj(Obj::new(table.id_of(def), PlayerId(0), Zone::BATTLEFIELD));
            g.state.zone_push(Zone::BATTLEFIELD, id); g.state.see_statics(); id
        };
        // Lord goes first to prove snapshots are not taken after earlier permanents already phased out.
        let lord = put(&mut game, &LORD);
        let bear = put(&mut game, &BEAR);
        let mut context = cx(&mut game);
        crate::counters::put(&mut context, bear, CounterKind::PlusOne, 2, PlayerId(0), crate::counters::How::Effect);
        phase_out(&mut context, &[lord, bear], None, false);
        assert!(Query::chars(&context, bear).has(Keyword::Lifelink));
        assert!(!crate::layers::chars(context.cards(), context.s(), &context.g.log, bear).has(Keyword::Lifelink), "projected values were permanently frozen");
        assert_eq!(Query::chars(&context, bear).power, Some(4));
        assert_eq!(crate::ops::damage(&mut context, bear, Target::Player(PlayerId(1)), 2, false), 2);
        assert_eq!(context.s().player(PlayerId(0)).life, 22);
        phase_in(&mut context, &[lord, bear]);
        assert!(context.s().phased_last_known(bear).is_none());
        assert!(Query::chars(&context, bear).has(Keyword::Lifelink));
        assert_eq!(context.s().obj(bear).counters(CounterKind::PlusOne), 2);
    }

    #[test]
    fn phase_in_recomputes_expired_effects_and_second_phase_out_refreshes_snapshot() {
        let (mut game, bear, _, _) = game();
        let mut context = cx(&mut game);
        cantrip_api::Game::gain_control(&mut context, bear, bear, PlayerId(1), Duration::EndOfTurn);
        cantrip_api::Game::add_effect(&mut context, bear, bear, EffectKind::AddKeywords(Keywords::of(&[Keyword::Lifelink])), Duration::EndOfTurn);
        cantrip_api::Game::add_effect(&mut context, bear, bear, EffectKind::ChangeText { from: Word::Subtype(Subtype::Forest), to: Word::Subtype(Subtype::Island) }, Duration::EndOfTurn);
        phase_out(&mut context, &[bear], None, false);
        let first = context.s().obj(bear).marks.phased.unwrap().last_known;
        context.st().effects_retain(|e| e.duration != Duration::EndOfTurn);
        assert_eq!(Query::controller(&context, bear), PlayerId(1));
        assert!(Query::chars(&context, bear).has(Keyword::Lifelink));
        assert_eq!(Query::words(&context, bear).subtype(Subtype::Forest), Subtype::Island);
        assert_eq!(crate::ops::damage(&mut context, bear, Target::Player(PlayerId(0)), 1, false), 1);
        assert_eq!(context.s().player(PlayerId(1)).life, 21, "expired control failed to use phased-in controller snapshot");
        phase_in(&mut context, &[bear]);
        assert_eq!(Query::controller(&context, bear), PlayerId(0));
        assert!(!Query::chars(&context, bear).has(Keyword::Lifelink));
        assert_eq!(Query::words(&context, bear).subtype(Subtype::Forest), Subtype::Forest);
        phase_out(&mut context, &[bear], None, false);
        assert_ne!(context.s().obj(bear).marks.phased.unwrap().last_known, first);
        assert!(!Query::chars(&context, bear).has(Keyword::Lifelink), "second snapshot reused first phase-out");
    }

    #[test]
    fn ability_loss_before_phase_out_is_in_snapshot_and_protection_checks_use_its_quality() {
        let (mut game, bear, _, _) = game();
        game.state.update_turn(|t| t.number = 1);
        let warden = game.state.push_obj(Obj::new(game.cards.id_of(&BEAR), PlayerId(1), Zone::BATTLEFIELD));
        game.state.zone_push(Zone::BATTLEFIELD, warden);
        let mut context = cx(&mut game);
        cantrip_api::Game::add_effect(&mut context, bear, bear, EffectKind::AddKeywords(Keywords::of(&[Keyword::Lifelink])), Duration::EndOfTurn);
        cantrip_api::Game::add_effect(&mut context, bear, bear, EffectKind::LoseAllAbilities, Duration::EndOfTurn);
        cantrip_api::Game::add_effect(&mut context, bear, bear, EffectKind::SetColors(ColorSet::of(Color::Red)), Duration::EndOfTurn);
        cantrip_api::Game::add_effect(&mut context, bear, warden, EffectKind::Protection(ColorSet::of(Color::Red)), Duration::Indefinite);
        phase_out(&mut context, &[bear], None, false);
        context.st().effects_retain(|e| e.duration != Duration::EndOfTurn);
        assert!(!Query::chars(&context, bear).has(Keyword::Lifelink));
        assert_eq!(Query::chars(&context, bear).colors, ColorSet::of(Color::Red));
        assert!(crate::layers::chars(context.cards(), context.s(), &context.g.log, warden).protection.has(Color::Red));
        assert_eq!(crate::ops::protection_prevents(&context, bear, Target::Object(warden), false), Some(warden));
        assert!(!crate::layers::can_target(context.cards(), context.s(), &context.g.log, &context.ability_asker(bear, PlayerId(0), 0), Target::Object(warden)));
        assert_eq!(crate::ops::damage(&mut context, bear, Target::Object(warden), 1, false), 0);
        assert_eq!(context.s().obj(warden).damage, 0);
        phase_in(&mut context, &[bear]);
        assert_eq!(Query::chars(&context, bear).colors, ColorSet::NONE);
    }

    #[test]
    fn phasing_snapshot_and_queries_round_trip_through_undo_redo() {
        let (mut game, bear, _, _) = game();
        let mut context = cx(&mut game);
        cantrip_api::Game::add_effect(&mut context, bear, bear, EffectKind::AddKeywords(Keywords::of(&[Keyword::Lifelink])), Duration::EndOfTurn);
        let before = context.s().clone_with_journal();
        let mark = context.s().mark();
        phase_out(&mut context, &[bear], None, false);
        let after = context.s().clone_with_journal();
        let redos = context.st().step_back(mark);
        assert!(context.s() == &before);
        assert!(context.s().phased_last_known(bear).is_none());
        context.st().step_forward(redos);
        assert!(context.s() == &after);
        assert!(Query::chars(&context, bear).has(Keyword::Lifelink));
    }
}
