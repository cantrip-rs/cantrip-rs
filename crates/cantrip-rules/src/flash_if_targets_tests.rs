//! "You may cast this spell as though it had flash if it targets [quality]" (`CardDef::flash_if_targets`, CR 307.5, 601.3b): when a
//! sorcery couldn't be cast, the spell is offered only for such a target and a cast for another is taken back; at a time a sorcery
//! could be cast, or by another permission to cast it as though it had flash, any legal target will do. Its flashback, a cost it
//! is cast for (CR 118.9), is held to the same.

use crate::actions::priority_options;
use crate::{Cx, Game, Setup};
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

fn nothing(_: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> {
    Ok(())
}

fn permanent(q: &dyn Query, _: &Asker, target: Target) -> bool {
    matches!(target, Target::Object(id) if q.obj(id).zone.is(ZoneKind::Battlefield))
}

fn your_permanent(q: &dyn Query, asker: &Asker, target: Target) -> bool {
    matches!(target, Target::Object(id) if q.controller(id) == asker.controller)
}

static PHOTO: CardDef = CardDef {
    name: "Flash Targets Test Photo",
    types: TypeSet::of(&[CardType::Sorcery]),
    spell: spell(&[target(permanent)], nothing),
    flash_if_targets: Some(your_permanent),
    ways: &[way(Cost::NONE, ZoneKind::Graveyard, "Flashback {0}").exile_after()],
    ..CardDef::BLANK
};
/// The same without the permission.
static SLOW: CardDef = CardDef { name: "Flash Targets Test Slow", flash_if_targets: None, ..PHOTO };
/// The same with its target asked for once the cast has begun, not named with the action that casts it.
static LATE: CardDef = CardDef { name: "Flash Targets Test Late", late_targets: true, ..PHOTO };
static RELIC: CardDef = CardDef { name: "Flash Targets Test Relic", types: TypeSet::of(&[CardType::Artifact]), ..CardDef::BLANK };
/// "You may cast spells as though they had flash."
fn yours(_: &dyn Query, asker: &Asker, _: ObjectId, caster: PlayerId) -> bool {
    caster == asker.controller
}
static GRANTER: CardDef = CardDef { name: "Flash Targets Test Granter", types: TypeSet::of(&[CardType::Enchantment]), flash_rules: &[yours], ..CardDef::BLANK };

struct Table {
    game: Game,
    spell: ObjectId,
    yours: ObjectId,
    theirs: ObjectId,
}

/// Your priority in the first main phase of `active`: `spell` in `from`, a relic of yours where `with_yours`, one of theirs.
fn at(active: PlayerId, spell: &'static CardDef, from: Zone, with_yours: bool, others: &[&'static CardDef]) -> Table {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&PHOTO, &SLOW, &LATE, &RELIC, &GRANTER])));
    let deck = vec![table.id_of(&RELIC); 20];
    let mut game = Game::new(table, &Setup { decks: vec![deck.clone(), deck], ..Default::default() });
    while !game.state.agenda.is_empty() {
        game.state.frame_remove(0);
    }
    game.state.update_turn(|t| {
        t.number = 3;
        t.active = active;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    game.state.update_player(active, |p| p.turn_began = 3);
    game.state.frame_push(Frame::new(FrameKind::Priority));
    let mut put = |def: &'static CardDef, owner: PlayerId, zone: Zone| {
        let id = game.state.push_obj(Obj::new(table.id_of(def), owner, zone));
        game.state.zone_push(zone, id);
        id
    };
    let spell = put(spell, YOU, from);
    let yours = if with_yours { put(&RELIC, YOU, Zone::BATTLEFIELD) } else { ObjectId::default() };
    let theirs = put(&RELIC, THEM, Zone::BATTLEFIELD);
    for def in others {
        put(def, YOU, Zone::BATTLEFIELD);
    }
    game.state.see_statics();
    Table { game, spell, yours, theirs }
}

/// The targets among the two relics the spell is offered for, none where it is not offered.
fn offered(t: &mut Table) -> Vec<Target> {
    let mut cx = Cx { g: &mut t.game, frame: 0, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
    let relics = [Target::Object(t.yours), Target::Object(t.theirs)];
    let options = priority_options(&mut cx, YOU);
    let candidates = options.iter().filter(|o| o.kind == ActionKind::CastSpell && o.source == Some(t.spell)).flat_map(|o| o.target_candidates.iter().copied());
    candidates.filter(|c| relics.contains(c)).collect()
}

#[test]
fn it_is_offered_for_such_a_target_alone_when_no_sorcery_could_be_cast() {
    for from in [Zone::hand(YOU), Zone::graveyard(YOU)] {
        let mut t = at(THEM, &PHOTO, from, true, &[]);
        assert_eq!(offered(&mut t), vec![Target::Object(t.yours)], "{from:?}");
        // Without a permanent of yours there is nothing it could target, so no cast to offer.
        assert_eq!(offered(&mut at(THEM, &PHOTO, from, false, &[])), Vec::new(), "{from:?}");
        // A sorcery without the words is not offered then at all.
        assert_eq!(offered(&mut at(THEM, &SLOW, from, true, &[])), Vec::new(), "{from:?}");
    }
}

#[test]
fn any_legal_target_will_do_at_sorcery_timing_or_by_another_permission() {
    for from in [Zone::hand(YOU), Zone::graveyard(YOU)] {
        let mut t = at(YOU, &PHOTO, from, true, &[]);
        assert_eq!(offered(&mut t), vec![Target::Object(t.yours), Target::Object(t.theirs)], "{from:?}");
        let mut t = at(THEM, &PHOTO, from, true, &[&GRANTER]);
        assert_eq!(offered(&mut t), vec![Target::Object(t.yours), Target::Object(t.theirs)], "{from:?}");
    }
}

/// Whether a cast for that relic, announced with the action or when the cast asks for it, is made.
fn cast_at(t: &mut Table, theirs: bool) -> bool {
    let target = Target::Object(if theirs { t.theirs } else { t.yours });
    t.game.run();
    let r = t.game.pending().cloned().expect("priority");
    let RequestKind::Priority { options } = &r.kind else { panic!("{:?}", r.kind) };
    let option = options.iter().find(|o| o.kind == ActionKind::CastSpell && o.source == Some(t.spell)).expect("the spell is offered");
    let late = option.target_candidates.is_empty();
    let action = Action { targets: if late { Vec::new() } else { vec![target] }, ..Action::of(option) };
    if t.game.answer(r.id, r.player, Answer::Act(action)).is_err() {
        return false;
    }
    t.game.run();
    if late {
        let r = t.game.pending().cloned().expect("its target");
        assert!(matches!(&r.kind, RequestKind::ChooseTarget { candidates, .. } if candidates.contains(&target)), "{:?}", r.kind);
        t.game.answer(r.id, r.player, Answer::Targets(vec![target])).expect("a legal target");
        t.game.run();
    }
    t.game.state.stack.iter().any(|item| item.kind == StackKind::Spell)
}

#[test]
fn a_cast_for_another_target_is_not_made() {
    assert!(cast_at(&mut at(THEM, &PHOTO, Zone::hand(YOU), true, &[]), false));
    assert!(!cast_at(&mut at(THEM, &PHOTO, Zone::hand(YOU), true, &[]), true));
    assert!(cast_at(&mut at(YOU, &PHOTO, Zone::hand(YOU), true, &[]), true));
    assert!(cast_at(&mut at(THEM, &PHOTO, Zone::hand(YOU), true, &[&GRANTER]), true));
}

/// CR 601.3b, 601.2c: a target chosen after the cast has begun is held to it as well, and the spell goes back where it was.
#[test]
fn a_cast_that_chooses_another_target_once_begun_is_taken_back() {
    assert!(cast_at(&mut at(THEM, &LATE, Zone::hand(YOU), true, &[]), false));
    let mut t = at(THEM, &LATE, Zone::hand(YOU), true, &[]);
    assert!(!cast_at(&mut t, true));
    assert!(t.game.state.zone(Zone::hand(YOU)).contains(&t.spell), "back in hand");
    assert!(cast_at(&mut at(YOU, &LATE, Zone::hand(YOU), true, &[]), true));
    assert!(cast_at(&mut at(THEM, &LATE, Zone::hand(YOU), true, &[&GRANTER]), true));
}
