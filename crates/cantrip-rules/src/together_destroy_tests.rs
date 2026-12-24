//! Destruction as a part of what effects do at one time (`Together::Destroy`, CR 701.8a), over test cards shaped like an Aura
//! with umbra armor (CR 702.89a: "If enchanted permanent would be destroyed, instead remove all damage marked on it and
//! destroy this Aura"): it is judged as any destruction is - an indestructible permanent isn't destroyed (CR 702.12b), a
//! regeneration shield replaces it (CR 701.19a) - and what several effects replacing parts of one event destroy leaves in one
//! event (CR 614.6).

use crate::{Cx, Game, Setup};
use cantrip_api::Game as Rules;
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);

static CREATURE: CardDef = CardDef {
    name: "Together Destroy Creature",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(3),
    ..CardDef::BLANK
};
static INDESTRUCTIBLE: CardDef = CardDef {
    name: "Together Destroy Indestructible",
    types: TypeSet::of(&[CardType::Artifact]),
    keywords: Keywords::of(&[Keyword::Indestructible]),
    ..CardDef::BLANK
};

fn its_host_would_be_destroyed(q: &dyn Query, me: &Asker, p: &Proposal) -> bool {
    matches!(p, Proposal::ZoneChange(z) if z.destruction() && q.attached_to(me.source) == Some(z.object))
}
fn not_destroyed(_: &dyn Query, _: &Asker, p: &mut Proposal) {
    if let Proposal::ZoneChange(z) = p {
        z.replaced = true;
    }
}
fn destroy_this(_: &mut dyn cantrip_api::Game, me: &Asker, _: &[Replaced]) -> Vec<Together> {
    vec![Together::Destroy { permanent: me.source, by_rules: false }]
}
/// "If the permanent this is attached to would be destroyed, destroy this instead."
static GUARD: CardDef = CardDef {
    name: "Together Destroy Guard",
    types: TypeSet::of(&[CardType::Artifact]),
    replacements: &[replacement(ReplacementKind::ZoneChange, its_host_would_be_destroyed, not_destroyed, "Destroy this instead.").then(destroy_this)],
    ..CardDef::BLANK
};

fn game() -> Game {
    let table = Box::leak(Box::new(CardTable::new([&CREATURE, &INDESTRUCTIBLE, &GUARD])));
    let mut g = Game::new(table, &Setup { decks: vec![Vec::new(); 2], ..Default::default() });
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    g.state.update_turn(|t| {
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::Upkeep);
    });
    g.state.frame_push(Frame::new(FrameKind::Priority));
    g
}

fn put(g: &mut Game, def: &'static CardDef) -> ObjectId {
    let id = g.state.push_obj(Obj::new(g.cards.id_of(def), YOU, Zone::BATTLEFIELD));
    let timestamp = g.state.timestamp();
    g.state.update_obj(id, |o| o.timestamp = timestamp);
    g.state.zone_push(Zone::BATTLEFIELD, id);
    g.state.see_statics();
    id
}

fn guard_on(g: &mut Game, host: ObjectId) -> ObjectId {
    let guard = put(g, &GUARD);
    g.state.update_obj(guard, |o| o.attached_to = Some(host));
    g.state.see_statics();
    guard
}

fn cx(g: &mut Game) -> Cx<'_> {
    Cx { g, frame: 0, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

fn in_graveyard(g: &Game, id: ObjectId) -> bool {
    g.state.obj(id).became.is_some_and(|new| g.state.obj(new).zone.is(ZoneKind::Graveyard))
}

fn stays(g: &Game, id: ObjectId) -> bool {
    g.state.battlefield().contains(&id)
}

/// Both are put into their owner's graveyard; one named twice is destroyed once.
#[test]
fn the_permanents_named_are_destroyed_once_each() {
    let mut g = game();
    let (one, other) = (put(&mut g, &CREATURE), put(&mut g, &CREATURE));
    cx(&mut g).together(&[Together::Destroy { permanent: one, by_rules: false }, Together::Destroy { permanent: other, by_rules: false }, Together::Destroy { permanent: one, by_rules: false }]);
    assert!(in_graveyard(&g, one) && in_graveyard(&g, other));
    assert_eq!(g.state.zone(Zone::graveyard(YOU)).len(), 2);
}

/// CR 702.12b: the indestructible one stays, and the other part of the event still happens.
#[test]
fn an_indestructible_permanent_is_not_destroyed() {
    let mut g = game();
    let (plate, creature) = (put(&mut g, &INDESTRUCTIBLE), put(&mut g, &CREATURE));
    cx(&mut g).together(&[Together::Destroy { permanent: plate, by_rules: false }, Together::Destroy { permanent: creature, by_rules: false }]);
    assert!(stays(&g, plate));
    assert!(in_graveyard(&g, creature));
}

/// CR 701.19a: a regeneration shield replaces it, and is used up.
#[test]
fn a_regeneration_shield_replaces_it() {
    let mut g = game();
    let creature = put(&mut g, &CREATURE);
    cx(&mut g).add_effect(creature, creature, EffectKind::RegenerationShield, Duration::EndOfTurn);
    cx(&mut g).together(&[Together::Destroy { permanent: creature, by_rules: false }]);
    assert!(stays(&g, creature) && g.state.obj(creature).tapped);
    cx(&mut g).together(&[Together::Destroy { permanent: creature, by_rules: false }]);
    assert!(in_graveyard(&g, creature));
}

/// CR 614.6: one event would destroy two guarded creatures and an unguarded one. The guards are destroyed in their place.
#[test]
fn what_replaces_two_destructions_destroys_both_guards() {
    let mut g = game();
    let (first, second, bare) = (put(&mut g, &CREATURE), put(&mut g, &CREATURE), put(&mut g, &CREATURE));
    let (guard, other) = (guard_on(&mut g, first), guard_on(&mut g, second));
    cx(&mut g).destroy_all(&[first, second, bare]);
    assert!(stays(&g, first) && stays(&g, second));
    assert!(in_graveyard(&g, bare) && in_graveyard(&g, guard) && in_graveyard(&g, other));
}

/// The event that would destroy the creature destroys its guard too: the creature stays and the guard is destroyed once.
#[test]
fn a_guard_destroyed_with_its_host_still_saves_it() {
    let mut g = game();
    let creature = put(&mut g, &CREATURE);
    let guard = guard_on(&mut g, creature);
    cx(&mut g).destroy_all(&[creature, guard]);
    assert!(stays(&g, creature) && in_graveyard(&g, guard));
    assert_eq!(g.state.zone(Zone::graveyard(YOU)).len(), 1);
}
