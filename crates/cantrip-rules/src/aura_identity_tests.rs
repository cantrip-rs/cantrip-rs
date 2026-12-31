//! CR 400.7f: an enchanted permanent's leave ability can find only its Aura's permitted first graveyard incarnation.
use crate::{Cx, Game, Setup};
use cantrip_api::Game as Rules;
use cantrip_api::*;
use cantrip_state::PendingTrigger;
const YOU: PlayerId = PlayerId(0);
static HOST: CardDef = CardDef {
    name: "Aura identity host",
    types: TypeSet::of(&[CardType::Creature, CardType::Land]),
    power: Some(2),
    toughness: Some(2),
    ..CardDef::BLANK
};
fn creature(q: &dyn Query, _: &Asker, t: Target) -> bool {
    t.object()
        .is_some_and(|o| q.is_on_battlefield(o) && q.chars(o).is(CardType::Creature))
}
static AURA: CardDef = CardDef {
    name: "Aura identity Aura",
    types: TypeSet::of(&[CardType::Enchantment]),
    subtypes: SubtypeSet::of(&[Subtype::Aura]),
    enchant: Some(target(creature)),
    ..CardDef::BLANK
};
static EQUIPMENT: CardDef = CardDef {
    name: "Aura identity Equipment",
    types: TypeSet::of(&[CardType::Artifact]),
    subtypes: SubtypeSet::of(&[Subtype::Equipment]),
    ..CardDef::BLANK
};
/// "Lands are goaded." (CR 701.15b), a creature.
static GOADER: CardDef = CardDef {
    name: "Aura identity goader",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    goads: &[|q, _, id| q.chars(id).is(CardType::Land)],
    ..CardDef::BLANK
};
/// With no loyalty counters, put into the graveyard by the first check (CR 704.5i).
static WALKER: CardDef = CardDef {
    name: "Aura identity planeswalker",
    types: TypeSet::of(&[CardType::Planeswalker]),
    ..CardDef::BLANK
};
fn game() -> Game {
    game_of(2)
}
fn game_of(players: u8) -> Game {
    let cards = Box::leak(Box::new(CardTable::new([
        &HOST,
        &AURA,
        &EQUIPMENT,
        &GRAVEYARD_AURA,
        &GOADER,
        &WALKER,
    ])));
    let mut g = Game::new(
        cards,
        &Setup {
            decks: vec![vec![]; players as usize],
            ..Default::default()
        },
    );
    for i in 0..players {
        g.state
            .update_player(PlayerId(i), |p| p.drew_from_empty = false);
    }
    g
}
fn put(g: &mut Game, def: &'static CardDef) -> ObjectId {
    let o = g
        .state
        .push_obj(Obj::new(g.cards.id_of(def), YOU, Zone::BATTLEFIELD));
    g.state.zone_push(Zone::BATTLEFIELD, o);
    g.state.see_statics();
    o
}
fn position() -> (Game, ObjectId, ObjectId) {
    let mut g = game();
    let h = put(&mut g, &HOST);
    let a = put(&mut g, &AURA);
    g.state.update_obj(a, |o| o.attached_to = Some(h));
    (g, h, a)
}
fn cx(g: &mut Game) -> Cx<'_> {
    Cx {
        g,
        frame: usize::MAX,
        cursor: 0,
        mana_source: None,
        entering: None,
        lineage: vec![], damage: None,
        asked_at: None,
        doer: None,
        producing: None, reached: None,
    }
}
fn moved(g: &mut Game, ids: &[ObjectId], to: Zone, reason: ZoneReason) {
    let moves: Vec<_> = ids.iter().map(|&o| crate::ops::Moving::to(o, to)).collect();
    crate::ops::move_together(&mut cx(g), &moves, reason);
}
fn find(q: &dyn Query, a: ObjectId, host: ObjectId) -> Option<ObjectId> {
    let found = q.found_aura_after_enchanted_left(a, host);
    assert!(found.len() < 2, "one card for a permanent that is no merged one");
    found.first().copied()
}
#[test]
fn simultaneous_host_and_aura_departures_are_found() {
    let (mut g, h, a) = position();
    moved(&mut g, &[h, a], Zone::graveyard(YOU), ZoneReason::Destroy);
    assert_eq!(find(&cx(&mut g), a, h), g.state.obj(a).became);
}
#[test]
fn unattached_aura_sba_after_host_leaves_is_found() {
    let (mut g, h, a) = position();
    moved(&mut g, &[h], Zone::graveyard(YOU), ZoneReason::Destroy);
    crate::settle::state_based_actions(&mut cx(&mut g)).unwrap();
    assert_eq!(find(&cx(&mut g), a, h), g.state.obj(a).became);
}
/// What an attachment that has left was attached to (CR 608.2h): a permanent that left with it or after it, never one that had
/// left before it, whatever then moved the attachment and wherever it went.
#[test]
fn a_departed_attachment_was_attached_to_what_was_still_there_as_it_left() {
    for exiled in [false, true] {
        let to = if exiled { Zone::exile(YOU) } else { Zone::graveyard(YOU) };
        let after = |act: &dyn Fn(&mut Game, ObjectId, ObjectId)| {
            let (mut g, h, a) = position();
            assert_eq!(cx(&mut g).last_attached_to(a), Some(h), "both there");
            act(&mut g, h, a);
            assert!(g.state.obj(a).became.is_some());
            let now = cx(&mut g).last_attached_to(a);
            assert!(now.is_none() || now == Some(h));
            now.is_some()
        };
        assert!(after(&|g, h, a| moved(g, &[h, a], to, ZoneReason::Other)), "together");
        assert!(after(&|g, h, a| moved(g, &[a, h], to, ZoneReason::Other)), "together, the Aura listed first");
        assert!(after(&|g, _, a| moved(g, &[a], to, ZoneReason::Other)), "the Aura alone");
        assert!(after(&|g, h, a| {
            moved(g, &[a], to, ZoneReason::Other);
            moved(g, &[h], to, ZoneReason::Other);
        }), "the Aura first");
        assert!(!after(&|g, h, a| {
            moved(g, &[h], to, ZoneReason::Other);
            moved(g, &[a], to, ZoneReason::Other);
        }), "the host first, the Aura by the same effect before any state-based action");
        assert!(!after(&|g, h, _| {
            moved(g, &[h], to, ZoneReason::Other);
            crate::settle::state_based_actions(&mut cx(g)).unwrap();
        }), "the host first, the Aura by the state-based action");
    }
}
/// One check of the state-based actions that puts away both, each for a reason of its own, is one event (CR 704.3).
#[test]
fn an_aura_and_its_host_put_away_by_one_check_left_together() {
    let (mut g, h, a) = position();
    // The host dies of its damage; the Aura, a creature itself, can enchant nothing (CR 303.4d).
    g.state.update_obj(h, |o| o.damage = 2);
    Rules::add_effect(&mut cx(&mut g), a, a, EffectKind::AddTypes(TypeSet::of(&[CardType::Creature])), Duration::Indefinite);
    crate::settle::state_based_actions(&mut cx(&mut g)).unwrap();
    assert!(g.state.obj(h).became.is_some() && g.state.obj(a).became.is_some());
    assert_eq!(cx(&mut g).last_attached_to(a), Some(h));
}
/// An Aura that leaves the game with its owner, who loses in the very check that puts away what it enchants, left with it (CR
/// 704.3, 800.4a); one whose owner loses after the enchanted permanent had left was attached to nothing.
#[test]
fn an_aura_whose_owner_loses_as_its_host_dies_left_with_it() {
    for together in [true, false] {
        let mut g = game_of(3);
        let (h, a) = (put(&mut g, &HOST), put(&mut g, &AURA));
        // Yours to control, another player's to take along.
        g.state.update_obj(a, |o| (o.attached_to, o.owner) = (Some(h), PlayerId(1)));
        if together {
            g.state.update_obj(h, |o| o.damage = 2);
            g.state.update_player(PlayerId(1), |p| p.life = 0);
            crate::settle::state_based_actions(&mut cx(&mut g)).unwrap();
        } else {
            moved(&mut g, &[h], Zone::graveyard(YOU), ZoneReason::Other);
            crate::ops::lose_game(&mut cx(&mut g), PlayerId(1));
        }
        assert!(g.state.obj(h).became.is_some() && g.state.obj(a).zone.is(ZoneKind::Gone));
        assert_eq!(cx(&mut g).last_attached_to(a), together.then_some(h));
    }
}
/// `id`'s row as it would be if it left now, and the row it has once `leave` is done: with what it was in combat with, listed.
fn rows(g: &mut Game, id: ObjectId, leave: impl FnOnce(&mut Game)) -> [(LastKnown, [Vec<ObjectId>; 3]); 2] {
    let listed = |g: &Game, row: LastKnown| {
        let members = [row.blocked_creatures, row.blocking_creatures, row.banded_creatures].map(|run| g.state.members(run).to_vec());
        (LastKnown { blocked_creatures: Default::default(), blocking_creatures: Default::default(), banded_creatures: Default::default(), ..row }, members)
    };
    let row = crate::ops::departure_known_of(&mut cx(g), id);
    let before = listed(g, row);
    leave(g);
    assert!(g.state.obj(id).zone.is(ZoneKind::Gone));
    let after = listed(g, *g.state.last_known(id).expect("it left"));
    [before, after]
}
/// Three players' game with a creature you control that PlayerId(1) owns, who takes it along as they lose.
fn borrowed() -> (Game, ObjectId) {
    let mut g = game_of(3);
    let h = put(&mut g, &HOST);
    g.state.update_obj(h, |o| o.owner = PlayerId(1));
    (g, h)
}
/// `PlayerId(1)` loses in a check of the state-based actions, which puts away what else it would: one event (CR 704.3, 800.4a), so
/// what leaves with them is last known (CR 603.10a, 608.2h) as it was before any of it.
fn loses_in_the_check(g: &mut Game) {
    g.state.update_player(PlayerId(1), |p| p.life = 0);
    crate::settle::state_based_actions(&mut cx(g)).unwrap();
}
fn becomes_a_creature(g: &mut Game, id: ObjectId) {
    Rules::add_effect(&mut cx(g), id, id, EffectKind::AddTypes(TypeSet::of(&[CardType::Creature])), Duration::Indefinite);
    Rules::add_effect(&mut cx(g), id, id, EffectKind::Pump(3, 3), Duration::Indefinite);
}
fn attacks(id: ObjectId, target: Target, attacked_as: TypeSet) -> cantrip_state::Attacker {
    cantrip_state::Attacker { blocked: true, ..cantrip_state::Attacker::new(id, target, YOU, attacked_as) }
}
/// The Aura, a creature itself, can enchant nothing (CR 303.4d).
#[test]
fn a_permanent_whose_owner_loses_as_its_aura_goes_was_enchanted() {
    let (mut g, h) = borrowed();
    let a = put(&mut g, &AURA);
    g.state.update_obj(a, |o| o.attached_to = Some(h));
    becomes_a_creature(&mut g, a);
    let [before, after] = rows(&mut g, h, loses_in_the_check);
    assert!(g.state.obj(a).became.is_some());
    assert!(before.0.enchanted && before.0.modified);
    assert_eq!(after, before);
    assert!(cx(&mut g).battlefield_source_is_enchanted(h));
}
/// An Equipment that is a creature becomes unattached (CR 301.5c, 704.5p).
#[test]
fn a_permanent_whose_owner_loses_as_its_equipment_comes_off_was_modified() {
    let (mut g, h) = borrowed();
    let e = put(&mut g, &EQUIPMENT);
    g.state.update_obj(e, |o| o.attached_to = Some(h));
    becomes_a_creature(&mut g, e);
    let [before, after] = rows(&mut g, h, loses_in_the_check);
    assert_eq!(g.state.obj(e).attached_to, None);
    assert!(before.0.modified);
    assert_eq!(after, before);
}
#[test]
fn a_permanent_whose_owner_loses_as_what_goads_it_dies_was_goaded() {
    let (mut g, h) = borrowed();
    let goader = put(&mut g, &GOADER);
    g.state.update_obj(goader, |o| o.damage = 1);
    let [before, after] = rows(&mut g, h, loses_in_the_check);
    assert!(g.state.obj(goader).became.is_some());
    assert!(before.0.goaded);
    assert_eq!(after, before);
}
#[test]
fn a_blocker_whose_owner_loses_as_the_attacker_dies_was_blocking_it() {
    let (mut g, h) = borrowed();
    let attacker = put(&mut g, &HOST);
    g.state.update_obj(attacker, |o| o.damage = 2);
    g.state.update_turn(|t| t.set_step(Step::DeclareBlockers));
    g.state.set_attackers(vec![attacks(attacker, Target::Player(YOU), TypeSet::NONE)]);
    g.state.set_blocks(vec![cantrip_state::Block { blocker: h, attacker, first_strike: false }]);
    g.state.set_blockers(vec![h]);
    let [before, after] = rows(&mut g, h, loses_in_the_check);
    assert!(g.state.obj(attacker).became.is_some());
    assert_eq!(before.1[0], [attacker]);
    assert_eq!(after, before);
}
#[test]
fn an_attacker_whose_owner_loses_as_the_planeswalker_goes_was_attacking_it() {
    let (mut g, h) = borrowed();
    let walker = put(&mut g, &WALKER);
    g.state.update_turn(|t| t.set_step(Step::DeclareAttackers));
    g.state.set_attackers(vec![attacks(h, Target::Object(walker), TypeSet::of(&[CardType::Planeswalker]))]);
    let [before, after] = rows(&mut g, h, loses_in_the_check);
    assert!(g.state.obj(walker).became.is_some());
    assert_eq!(before.0.attacked, Target::Object(walker));
    assert_eq!(after, before);
}
/// An Equipment that comes off in the check that puts what it equips away, or that has its owner lose, was on it as it left:
/// one event (CR 704.3, 704.5p, 603.10a), told once.
#[test]
fn an_equipment_that_comes_off_as_its_host_leaves_was_on_it() {
    for loses in [false, true] {
        let (mut g, h) = borrowed();
        let e = put(&mut g, &EQUIPMENT);
        g.state.update_obj(e, |o| o.attached_to = Some(h));
        becomes_a_creature(&mut g, e);
        if loses {
            loses_in_the_check(&mut g);
        } else {
            g.state.update_obj(h, |o| o.damage = 2);
            crate::settle::state_based_actions(&mut cx(&mut g)).unwrap();
        }
        assert!(g.state.last_known(h).expect("it left").modified, "the owner loses: {loses}");
        let told: Vec<Event> = g.log.iter().map(|r| r.event).filter(|event| matches!(event, Event::Unattached { .. })).collect();
        assert_eq!(told, [Event::Unattached { attachment: e, from: h, equipped_left: true, enchanted_left: false }]);
        assert!(g.state.obj(e).became.is_none() && g.state.obj(e).attached_to.is_none(), "it stays, unattached");
    }
}
/// An Equipment the check puts away as the owner of what it equips loses in it was on it as it left (CR 704.3, 608.2h, 800.4a), as one
/// that stays was: what Shagrat, Loot Bearer counts where the legend rule takes one of two Equipment with one name.
#[test]
fn an_equipment_put_away_as_its_hosts_owner_loses_was_on_it() {
    let (mut g, h) = borrowed();
    let [stays, goes] = [0, 1].map(|_| put(&mut g, &EQUIPMENT));
    for e in [stays, goes] {
        g.state.update_obj(e, |o| o.attached_to = Some(h));
    }
    becomes_a_creature(&mut g, goes);
    g.state.update_obj(goes, |o| o.damage = 3);
    loses_in_the_check(&mut g);
    assert!(g.state.obj(h).zone.is(ZoneKind::Gone) && g.state.obj(goes).became.is_some() && g.state.obj(stays).became.is_none());
    let mut on_it = cantrip_mechanics::attach::equipment_last_attached_to(&cx(&mut g), h);
    on_it.sort_unstable();
    assert_eq!(on_it, [stays, goes]);
}
/// One whose host stays comes off in the same event as what else the check puts away, told once; one that dies itself was
/// attached as it left.
#[test]
fn an_equipment_that_comes_off_as_something_else_dies_comes_off_with_it() {
    for (regenerates, dies) in [(false, false), (true, false), (false, true)] {
        let mut g = game();
        let (h, other, e) = (put(&mut g, &HOST), put(&mut g, &HOST), put(&mut g, &EQUIPMENT));
        g.state.update_obj(e, |o| o.attached_to = Some(h));
        becomes_a_creature(&mut g, e);
        g.state.update_obj(other, |o| o.damage = 2);
        if regenerates {
            g.state.update_obj(h, |o| o.damage = 2);
            Rules::add_effect(&mut cx(&mut g), h, h, EffectKind::RegenerationShield, Duration::EndOfTurn);
        }
        if dies {
            g.state.update_obj(e, |o| o.damage = 3);
        }
        crate::settle::state_based_actions(&mut cx(&mut g)).unwrap();
        assert!(g.state.obj(other).became.is_some() && g.state.obj(h).became.is_none());
        let told: Vec<Event> = g.log.iter().map(|r| r.event).filter(|event| matches!(event, Event::Unattached { .. })).collect();
        assert_eq!(told, [Event::Unattached { attachment: e, from: h, equipped_left: false, enchanted_left: false }]);
        assert_eq!(cx(&mut g).attached_to(e), None);
        assert_eq!(cx(&mut g).last_attached_to(e), dies.then_some(h));
    }
}
/// What a player controlled only by an effect goes back to its owner as they leave (CR 800.4a), with their own permanents: an Aura they had
/// taken still modified theirs as it last existed (CR 700.9, 608.2h).
#[test]
fn a_leaving_players_permanent_was_modified_by_the_aura_they_had_taken() {
    let mut g = game_of(3);
    let (h, a) = (put(&mut g, &HOST), put(&mut g, &AURA));
    g.state.update_obj(h, |o| (o.owner, o.controller) = (PlayerId(1), PlayerId(1)));
    g.state.update_obj(a, |o| o.attached_to = Some(h));
    Rules::add_effect(&mut cx(&mut g), a, a, EffectKind::Control(PlayerId(1)), Duration::Indefinite);
    crate::ops::settle_control(&mut cx(&mut g));
    assert_eq!(g.state.obj(a).controller, PlayerId(1));
    let [before, after] = rows(&mut g, h, |g| crate::ops::concede(&mut cx(g), PlayerId(1)));
    assert!(before.0.modified);
    assert_eq!(after, before);
}
#[test]
fn a_phased_out_attachment_is_read_as_it_phased_out() {
    let (mut g, h, a) = position();
    crate::phasing::phase_out(&mut cx(&mut g), &[h], None, false);
    assert_eq!(cx(&mut g).attached_to(a), None);
    assert_eq!(cx(&mut g).last_attached_to(a), Some(h), "it phased out with its host");
    let (mut g, h, a) = position();
    moved(&mut g, &[h], Zone::graveyard(YOU), ZoneReason::Other);
    crate::phasing::phase_out(&mut cx(&mut g), &[a], None, false);
    assert_eq!(cx(&mut g).last_attached_to(a), None, "its host had left");
}
#[test]
fn what_a_departed_attachment_was_attached_to_is_undone_and_redone() {
    let (mut g, h, a) = position();
    let before = g.at;
    let start = (g.state.mark(), g.log.len());
    let child = g.tree.add(before, (0, YOU, Answer::Pass), start, &[]);
    g.at = child;
    moved(&mut g, &[h], Zone::graveyard(YOU), ZoneReason::Other);
    crate::settle::state_based_actions(&mut cx(&mut g)).unwrap();
    assert_eq!(cx(&mut g).last_attached_to(a), None);
    g.goto(before);
    assert_eq!(cx(&mut g).last_attached_to(a), Some(h));
    g.goto(child);
    assert_eq!(cx(&mut g).last_attached_to(a), None);
}
#[test]
fn separate_same_cause_moves_do_not_qualify() {
    let (mut g, h, a) = position();
    moved(&mut g, &[h], Zone::graveyard(YOU), ZoneReason::Other);
    moved(&mut g, &[a], Zone::graveyard(YOU), ZoneReason::Other);
    assert_eq!(find(&cx(&mut g), a, h), None);
}
#[test]
fn aura_departing_before_host_does_not_qualify() {
    let (mut g, h, a) = position();
    moved(&mut g, &[a], Zone::graveyard(YOU), ZoneReason::Other);
    moved(&mut g, &[h], Zone::graveyard(YOU), ZoneReason::Other);
    assert_eq!(find(&cx(&mut g), a, h), None);
}
#[test]
fn wrong_old_host_does_not_qualify() {
    let (mut g, h, a) = position();
    let wrong = put(&mut g, &HOST);
    moved(&mut g, &[h, a], Zone::graveyard(YOU), ZoneReason::Destroy);
    assert_eq!(find(&cx(&mut g), a, wrong), None);
}
#[test]
fn unattached_aura_sba_with_host_still_present_does_not_qualify() {
    let (mut g, h, a) = position();
    g.state.update_obj(a, |o| o.attached_to = None);
    crate::settle::state_based_actions(&mut cx(&mut g)).unwrap();
    assert_eq!(find(&cx(&mut g), a, h), None);
}
#[test]
fn equipment_does_not_get_aura_exception() {
    let (mut g, h, _) = position();
    let a = put(&mut g, &EQUIPMENT);
    g.state.update_obj(a, |o| o.attached_to = Some(h));
    moved(&mut g, &[h, a], Zone::graveyard(YOU), ZoneReason::Other);
    assert_eq!(find(&cx(&mut g), a, h), None);
}
#[test]
fn first_incarnation_moved_again_is_not_followed() {
    let (mut g, h, a) = position();
    moved(&mut g, &[h, a], Zone::graveyard(YOU), ZoneReason::Other);
    let first = g.state.obj(a).became.unwrap();
    moved(&mut g, &[first], Zone::hand(YOU), ZoneReason::Other);
    let second = g.state.obj(first).became.unwrap();
    moved(&mut g, &[second], Zone::graveyard(YOU), ZoneReason::Other);
    assert_eq!(find(&cx(&mut g), a, h), None);
}
#[test]
fn aura_exiled_instead_is_not_found() {
    let (mut g, h, a) = position();
    moved(&mut g, &[h, a], Zone::exile(YOU), ZoneReason::Exile);
    assert_eq!(find(&cx(&mut g), a, h), None);
}

#[test]
fn simultaneous_aura_first_in_move_order_still_finds_host() {
    let (mut g, h, a) = position();
    moved(&mut g, &[a, h], Zone::graveyard(YOU), ZoneReason::Other);
    assert_eq!(find(&cx(&mut g), a, h), g.state.obj(a).became);
}
#[test]
fn aura_uses_owners_graveyard_not_trigger_controllers() {
    let (mut g, h, a) = position();
    g.state.update_obj(a, |o| o.owner = PlayerId(1));
    moved(&mut g, &[h, a], Zone::graveyard(YOU), ZoneReason::Other);
    let found = find(&cx(&mut g), a, h).unwrap();
    assert_eq!(g.state.obj(found).zone, Zone::graveyard(PlayerId(1)));
}
#[test]
fn host_reentry_does_not_erase_original_departure() {
    let (mut g, h, a) = position();
    moved(&mut g, &[h], Zone::graveyard(YOU), ZoneReason::Other);
    let first = g.state.obj(h).became.unwrap();
    cantrip_api::Game::put_onto_battlefield(&mut cx(&mut g), first, YOU, false).unwrap();
    crate::settle::state_based_actions(&mut cx(&mut g)).unwrap();
    assert_eq!(find(&cx(&mut g), a, h), g.state.obj(a).became);
}
#[test]
fn reattached_aura_cannot_be_found_by_original_hosts_ability() {
    let (mut g, h, a) = position();
    let next = put(&mut g, &HOST);
    moved(&mut g, &[h], Zone::graveyard(YOU), ZoneReason::Other);
    cantrip_api::Game::attach(&mut cx(&mut g), a, next);
    moved(&mut g, &[next, a], Zone::graveyard(YOU), ZoneReason::Other);
    assert_eq!(find(&cx(&mut g), a, h), None);
    assert_eq!(find(&cx(&mut g), a, next), g.state.obj(a).became);
}
#[test]
fn replaced_host_destruction_does_not_qualify() {
    let (mut g, h, a) = position();
    let mut c = cx(&mut g);
    c.add_effect(h, h, EffectKind::RegenerationShield, Duration::EndOfTurn);
    c.end_sentence();
    drop(c);
    moved(&mut g, &[h, a], Zone::graveyard(YOU), ZoneReason::Destroy);
    assert!(g.state.obj(h).became.is_none());
    assert_eq!(find(&cx(&mut g), a, h), None);
}
#[test]
fn aura_departure_replaced_by_exile_does_not_qualify() {
    let (mut g, h, a) = position();
    let moves = [
        crate::ops::Moving::to(h, Zone::graveyard(YOU)),
        crate::ops::Moving::to(a, Zone::exile(YOU)),
    ];
    crate::ops::move_together(&mut cx(&mut g), &moves, ZoneReason::Other);
    assert_eq!(find(&cx(&mut g), a, h), None);
}
#[test]
fn metadata_survives_copy_undo_redo_and_goto() {
    let (mut g, h, a) = position();
    let before = g.at;
    let start = (g.state.mark(), g.log.len());
    let child = g.tree.add(before, (0, YOU, Answer::Pass), start, &[]);
    g.at = child;
    moved(&mut g, &[h], Zone::graveyard(YOU), ZoneReason::Other);
    crate::settle::state_based_actions(&mut cx(&mut g)).unwrap();
    let arrived = find(&cx(&mut g), a, h).unwrap();
    let state = g.state.clone();
    let history = g.log.clone();
    let mut copy = g.clone();
    assert_eq!(find(&cx(&mut copy), a, h), Some(arrived));
    g.goto(before);
    assert_eq!(find(&cx(&mut g), a, h), None);
    assert!(g.state.obj(a).became.is_none());
    g.goto(child);
    assert_eq!(g.state, state);
    assert_eq!(g.log, history);
    assert_eq!(find(&cx(&mut g), a, h), Some(arrived));
}
#[test]
fn aura_metadata_fits_the_combined_event_budget() {
    // An Aura's host as it left and who put a card onto the battlefield fit in main's budget; which instance an ability
    // activated was is a record of its own (`Event::ByInstance`), and payments are numbered in 32 bits. The largest event is
    // the mana one payment spent from one source, a 32-bit count of each kind (`Event::ManaSpent`).
    assert_eq!(std::mem::size_of::<Event>(), 40);
    assert_eq!(std::mem::size_of::<Record>(), 64);
    println!(
        "Aura metadata layout: Event={} Record={} StackItem={} PendingTrigger={}",
        std::mem::size_of::<Event>(),
        std::mem::size_of::<Record>(),
        std::mem::size_of::<StackItem>(),
        std::mem::size_of::<PendingTrigger>()
    );
}

#[test]
fn attached_but_illegal_aura_sba_does_not_get_the_exception() {
    let (mut g, h, a) = position();
    let card = g.cards.id_of(&EQUIPMENT);
    g.state.update_obj(h, |o| o.copy = Some(Copiable::of(card)));
    g.state.see_statics();
    crate::settle::state_based_actions(&mut cx(&mut g)).unwrap();
    assert!(g.state.obj(h).became.is_none());
    assert!(g.state.obj(a).became.is_some());
    assert_eq!(find(&cx(&mut g), a, h), None);
}

fn graveyard_card(q: &dyn Query, _: &Asker, t: Target) -> bool {
    t.object().is_some_and(|id| {
        is_live(q, id)
            && q.obj(id).zone.is(ZoneKind::Graveyard)
            && q.chars(id).is(CardType::Creature)
    })
}
// Animate Dead and Spellweaver Volute establish that an Aura's enchanted object need not be a permanent.
static GRAVEYARD_AURA: CardDef = CardDef {
    name: "Aura identity graveyard-card Aura",
    enchant: Some(target(graveyard_card)),
    ..AURA
};
fn graveyard_position() -> (Game, ObjectId, ObjectId) {
    let mut g = game();
    let former = put(&mut g, &HOST);
    moved(&mut g, &[former], Zone::graveyard(YOU), ZoneReason::Other);
    let card = g.state.obj(former).became.unwrap();
    let aura = put(&mut g, &GRAVEYARD_AURA);
    g.state.update_obj(aura, |o| o.attached_to = Some(card));
    assert!(!cx(&mut g).battlefield_source_is_enchanted(card), "graveyard objects are outside the battlefield-source contract");
    assert!(cantrip_mechanics::targets::is_enchanted(&cx(&mut g), card), "the current-only query still sees the Aura");
    assert!(
        crate::attach::host_allows(&cx(&mut g), aura, card, false),
        "a legal graveyard-card attachment, not an illegal forced position"
    );
    assert!(!crate::settle::state_based_actions(&mut cx(&mut g)).unwrap());
    (g, card, aura)
}
fn assert_no_origin(g: &mut Game, aura: ObjectId, card: ObjectId) {
    let actual = g
        .log
        .iter()
        .find_map(|r| match r.event {
            Event::ZoneChange {
                old,
                enchanted_left,
                ..
            } if old == aura => Some(enchanted_left),
            _ => None,
        })
        .expect("Aura actually departed");
    assert_eq!(
        actual, None,
        "producer must not stamp a nonpermanent host's departure"
    );
    assert_eq!(find(&cx(g), aura, card), None);
}
#[test]
fn graveyard_card_departure_followed_by_aura_sba_is_not_battlefield_exception() {
    let (mut g, card, aura) = graveyard_position();
    moved(&mut g, &[card], Zone::hand(YOU), ZoneReason::Other);
    crate::settle::state_based_actions(&mut cx(&mut g)).unwrap();
    assert_no_origin(&mut g, aura, card);
}
#[test]
fn simultaneous_graveyard_card_and_aura_departure_is_not_battlefield_exception() {
    let (mut g, card, aura) = graveyard_position();
    let moves = [
        crate::ops::Moving::to(card, Zone::hand(YOU)),
        crate::ops::Moving::to(aura, Zone::graveyard(YOU)),
    ];
    crate::ops::move_together(&mut cx(&mut g), &moves, ZoneReason::Other);
    assert_no_origin(&mut g, aura, card);
}

#[test]
fn source_enchantment_uses_the_simultaneous_departure_view() {
    let (mut g, h, a) = position();
    assert!(cx(&mut g).battlefield_source_is_enchanted(h));
    moved(&mut g, &[a, h], Zone::graveyard(YOU), ZoneReason::Destroy);
    assert!(cx(&mut g).battlefield_source_is_enchanted(h));
    assert_eq!(cx(&mut g).attached_to(a), None);
    let row = crate::ops::last_known_of(&mut cx(&mut g), h);
    assert!(row.enchanted, "a later damage snapshot retains the departed source's fact");
}

/// "A modified creature died" (CR 700.9, 608.2h) asks the last-known row: a counter, an Equipment of any player's, or an Aura its
/// controller controlled, on it as it left - what left with it included, what had left before not.
#[test]
fn a_departed_permanent_was_modified_by_what_was_on_it_as_it_left() {
    let row_of = |attached: Option<(&'static CardDef, PlayerId)>, counter: bool, removed_first: bool, together: bool| {
        let mut g = game();
        let h = put(&mut g, &HOST);
        if counter {
            Rules::add_counters(&mut Cx { doer: Some(YOU), ..cx(&mut g) }, h, CounterKind::Charge, 1);
        }
        let a = attached.map(|(def, by)| {
            let a = put(&mut g, def);
            g.state.update_obj(a, |o| {
                o.attached_to = Some(h);
                o.controller = by;
            });
            a
        });
        if removed_first {
            moved(&mut g, &[a.unwrap()], Zone::graveyard(YOU), ZoneReason::Destroy);
        }
        let leaving: Vec<ObjectId> = if together { vec![a.unwrap(), h] } else { vec![h] };
        moved(&mut g, &leaving, Zone::graveyard(YOU), ZoneReason::Destroy);
        let modified = g.state.last_known(h).unwrap().modified;
        assert_eq!(crate::ops::last_known_of(&mut cx(&mut g), h).modified, modified, "a later snapshot keeps it");
        modified
    };
    let other = PlayerId(1);
    assert!(!row_of(None, false, false, false), "nothing on it");
    assert!(row_of(None, true, false, false), "a counter of any kind");
    assert!(row_of(Some((&AURA, YOU)), false, false, false), "its controller's Aura");
    assert!(row_of(Some((&AURA, YOU)), false, false, true), "an Aura that left with it");
    assert!(!row_of(Some((&AURA, YOU)), false, true, false), "an Aura that had left");
    assert!(!row_of(Some((&AURA, other)), false, false, false), "another player's Aura");
    assert!(row_of(Some((&EQUIPMENT, YOU)), false, false, false), "an Equipment");
    assert!(row_of(Some((&EQUIPMENT, other)), false, false, false), "another player's Equipment");
}

#[test]
fn source_enchantment_distinguishes_aura_removed_before_departure_and_equipment() {
    let (mut g, h, a) = position();
    moved(&mut g, &[a], Zone::graveyard(YOU), ZoneReason::Other);
    let equipment = put(&mut g, &EQUIPMENT);
    g.state.update_obj(equipment, |o| o.attached_to = Some(h));
    assert!(!cx(&mut g).battlefield_source_is_enchanted(h));
    moved(&mut g, &[h], Zone::graveyard(YOU), ZoneReason::Other);
    assert!(!cx(&mut g).battlefield_source_is_enchanted(h));
}

#[test]
fn source_enchantment_tracks_phasing() {
    let (mut g, h, _) = position();
    crate::phasing::phase_out(&mut cx(&mut g), &[h], None, false);
    assert!(cx(&mut g).battlefield_source_is_enchanted(h));
}

#[test]
fn source_enchantment_uses_the_attachments_current_copied_type_at_departure() {
    let (mut g, h, a) = position();
    let equipment = g.cards.id_of(&EQUIPMENT);
    g.state.update_obj(a, |o| o.copy = Some(Copiable::of(equipment)));
    assert!(!cx(&mut g).battlefield_source_is_enchanted(h));
    moved(&mut g, &[h], Zone::graveyard(YOU), ZoneReason::Other);
    let aura = g.cards.id_of(&AURA);
    g.state.update_obj(a, |o| o.copy = Some(Copiable::of(aura)));
    assert!(!cx(&mut g).battlefield_source_is_enchanted(h), "later type changes cannot rewrite the departure view");

    let (mut g, h, a) = position();
    let aura = g.cards.id_of(&AURA);
    g.state.update_obj(a, |o| o.copy = Some(Copiable::of(aura)));
    moved(&mut g, &[h], Zone::graveyard(YOU), ZoneReason::Other);
    let equipment = g.cards.id_of(&EQUIPMENT);
    g.state.update_obj(a, |o| o.copy = Some(Copiable::of(equipment)));
    assert!(cx(&mut g).battlefield_source_is_enchanted(h));
}

#[test]
fn source_enchantment_survives_simultaneous_ceasing_to_exist() {
    let (mut g, h, a) = position();
    crate::ops::cease_together(&mut cx(&mut g), &[(Zone::BATTLEFIELD, a), (Zone::BATTLEFIELD, h)]);
    assert!(cx(&mut g).battlefield_source_is_enchanted(h));
}

#[test]
fn source_enchantment_uses_layered_aura_subtypes_at_departure() {
    let (mut g, h, a) = position();
    Rules::add_effect(&mut cx(&mut g), a, a, EffectKind::LoseSubtypesOf(CardType::Enchantment), Duration::Indefinite);
    assert!(!cx(&mut g).battlefield_source_is_enchanted(h));
    moved(&mut g, &[h], Zone::graveyard(YOU), ZoneReason::Other);
    assert!(!cx(&mut g).battlefield_source_is_enchanted(h));

    let (mut g, h, a) = position();
    let equipment = g.cards.id_of(&EQUIPMENT);
    g.state.update_obj(a, |o| o.copy = Some(Copiable::of(equipment)));
    // An Aura is an enchantment type: an artifact gains it only as an enchantment too (CR 205.3d).
    Rules::add_effect(&mut cx(&mut g), a, a, EffectKind::AddTypes(TypeSet::of(&[CardType::Enchantment])), Duration::Indefinite);
    Rules::add_effect(&mut cx(&mut g), a, a, EffectKind::AddSubtype(Subtype::Aura), Duration::Indefinite);
    assert!(cx(&mut g).battlefield_source_is_enchanted(h));
    moved(&mut g, &[h], Zone::graveyard(YOU), ZoneReason::Other);
    assert!(cx(&mut g).battlefield_source_is_enchanted(h));
}

#[test]
fn aura_phased_out_separately_no_longer_enchants_a_live_host() {
    let (mut g, h, a) = position();
    crate::phasing::phase_out(&mut cx(&mut g), &[a], None, false);
    assert!(!cx(&mut g).battlefield_source_is_enchanted(h));
    moved(&mut g, &[h], Zone::graveyard(YOU), ZoneReason::Other);
    assert!(!cx(&mut g).battlefield_source_is_enchanted(h));
}

#[test]
fn aura_controller_does_not_change_enchanted_status() {
    let (mut g, h, a) = position();
    g.state.update_obj(a, |o| o.controller = PlayerId(1));
    assert!(cx(&mut g).battlefield_source_is_enchanted(h));
    moved(&mut g, &[h], Zone::graveyard(YOU), ZoneReason::Other);
    assert!(cx(&mut g).battlefield_source_is_enchanted(h));
}
