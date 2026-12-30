//! "You can't choose an untapped permanent as this spell's target as you cast it." (Dream Leash, Enthralling Hold): `TargetSpec::as_cast`,
//! a limit on the choice of the target as the spell is cast (CR 601.2c) and on nothing else. The spell is not offered with only targets
//! it refuses; once cast, a target that no longer passes it is legal as the spell resolves (CR 608.2b), and one that never did may be
//! chosen as the target is changed or a copy's is chosen anew (CR 115.7, 707.10c). What the slot's own `filter` asks is asked each time.

use crate::actions::stack_item;
use crate::resolve::target_legal;
use crate::targets::{item_target_candidates, slots_satisfiable, target_candidates};
use crate::{Cx, Game, Setup, ops};
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);

fn creature(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if q.is_on_battlefield(id) && q.chars(id).is(CardType::Creature))
}

fn tapped(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if q.obj(id).tapped)
}

fn nothing(_: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> {
    Ok(())
}

static BEAR: CardDef = CardDef { name: "Cast Limit Bear", types: TypeSet::of(&[CardType::Creature]), power: Some(2), toughness: Some(2), ..CardDef::BLANK };
static ROCK: CardDef = CardDef { name: "Cast Limit Rock", types: TypeSet::of(&[CardType::Artifact]), ..CardDef::BLANK };
/// "Target creature. You can't choose an untapped creature as this spell's target as you cast it."
static SPELL: CardDef = CardDef {
    name: "Cast Limit Spell",
    types: TypeSet::of(&[CardType::Instant]),
    spell: spell(&[target(creature).chosen_as_cast(tapped)], nothing),
    ..CardDef::BLANK
};

fn game() -> Game {
    let table = Box::leak(Box::new(CardTable::new([&BEAR, &ROCK, &SPELL])));
    let mut g = Game::new(table, &Setup { decks: vec![vec![], vec![]], ..Default::default() });
    g.state.frame_push(Frame::new(FrameKind::Resolve { serial: 1 }));
    g
}

fn put(g: &mut Game, card: &'static CardDef, zone: Zone, tapped: bool) -> ObjectId {
    let id = g.state.push_obj(Obj::new(g.cards.id_of(card), YOU, zone));
    g.state.zone_push(zone, id);
    g.state.update_obj(id, |o| o.tapped = tapped);
    id
}

fn cx(g: &mut Game) -> Cx<'_> {
    Cx { g, frame: 0, cursor: 0, mana_source: None, entering: None, lineage: vec![], damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

fn specs() -> &'static [TargetSpec] {
    SPELL.spell_targets()
}

/// The spell on the stack, cast on `at`.
fn cast_on(g: &mut Game, at: ObjectId) -> ObjectId {
    let spell = put(g, &SPELL, Zone::STACK, false);
    let ability = AbilityRef { card: g.cards.id_of(&SPELL), index: u8::MAX };
    g.state.stack_push(stack_item(StackKind::Spell, spell, ability, YOU, &[Target::Object(at)]));
    spell
}

#[test]
fn only_a_target_that_passes_it_is_chosen_as_the_spell_is_cast() {
    let mut g = game();
    let card = put(&mut g, &SPELL, Zone::hand(YOU), false);
    let _untapped = put(&mut g, &BEAR, Zone::BATTLEFIELD, false);
    // Tapped, and still no creature: the slot's own filter is asked beside it.
    let _tapped_rock = put(&mut g, &ROCK, Zone::BATTLEFIELD, true);
    let asker = Asker::spell(card, YOU);
    assert!(target_candidates(&cx(&mut g), &asker, &specs()[0]).is_empty());
    assert!(!slots_satisfiable(&cx(&mut g), &asker, specs()), "with only targets it refuses the spell has no legal announcement");

    let tapped = put(&mut g, &BEAR, Zone::BATTLEFIELD, true);
    assert_eq!(target_candidates(&cx(&mut g), &asker, &specs()[0]), [Target::Object(tapped)]);
    assert!(slots_satisfiable(&cx(&mut g), &asker, specs()));
}

#[test]
fn a_target_that_stopped_passing_it_is_legal_as_the_spell_resolves() {
    let mut g = game();
    let bear = put(&mut g, &BEAR, Zone::BATTLEFIELD, false);
    cast_on(&mut g, bear);
    assert!(target_legal(g.cards, &g.state, &g.log, &g.state.stack[0], 0));
    let rock = put(&mut g, &ROCK, Zone::BATTLEFIELD, true);
    let mut item = g.state.stack[0];
    g.state.set_item_targets(&mut item, &[Target::Object(rock)], &[0], &[]);
    g.state.stack_set(0, item);
    assert!(!target_legal(g.cards, &g.state, &g.log, &g.state.stack[0], 0), "what the slot's own filter asks is asked again");
}

#[test]
fn a_changed_or_copied_spells_new_target_need_not_pass_it() {
    let mut g = game();
    let bear = put(&mut g, &BEAR, Zone::BATTLEFIELD, true);
    let untapped = put(&mut g, &BEAR, Zone::BATTLEFIELD, false);
    let _rock = put(&mut g, &ROCK, Zone::BATTLEFIELD, true);
    let spell = cast_on(&mut g, bear);
    let item = g.state.stack[0];
    let asker = Asker::spell(spell, YOU);
    assert_eq!(item_target_candidates(&cx(&mut g), &asker, &specs()[0], &[], &item, None), [Target::Object(bear), Target::Object(untapped)]);

    let _ = ops::copy_spell(&mut cx(&mut g), spell, YOU, true);
    let request = g.state.agenda[0].pending.as_ref().expect("the copy may have a new target");
    let RequestKind::ChooseTarget { candidates, .. } = &request.kind else { panic!("unexpected prompt {:?}", request.kind) };
    assert!(candidates.contains(&Target::Object(untapped)));
}
