//! "For each opponent, choose target ... that player controls" (`TargetSpec::EACH_OPPONENT` with a `min` of 1), alone on a spell or a
//! triggered ability: each opponent's slot is judged for that opponent, and one with nothing to choose from leaves no legal announcement
//! (CR 601.2c) or removes the ability from the stack (CR 603.3d).
use crate::actions::{priority_options, stack_item};
use crate::{ops, Cx, Game, Setup};
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);
const SECOND: PlayerId = PlayerId(1);
const THIRD: PlayerId = PlayerId(2);

static STONE: CardDef = CardDef { name: "Each Opponent Test Stone", types: TypeSet::of(&[CardType::Artifact]), ..CardDef::BLANK };

fn permanent_of_the_slots_opponent(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if q.obj(id).zone.is(ZoneKind::Battlefield) && Some(q.obj(id).controller) == q.slot_opponent())
}

fn nothing(_: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> {
    Ok(())
}

/// {0} sorcery: "For each opponent, choose target permanent that player controls."
static REQUIRED: CardDef = CardDef {
    name: "Each Opponent Test Required",
    has_cost: true,
    types: TypeSet::of(&[CardType::Sorcery]),
    spell: spell(&[target(permanent_of_the_slots_opponent).between(1, TargetSpec::EACH_OPPONENT)], nothing),
    ..CardDef::BLANK
};

/// {0} sorcery: "For each opponent, choose up to one target permanent that player controls."
static UP_TO_ONE: CardDef = CardDef {
    name: "Each Opponent Test Up To One",
    has_cost: true,
    types: TypeSet::of(&[CardType::Sorcery]),
    spell: spell(&[target(permanent_of_the_slots_opponent).between(0, TargetSpec::EACH_OPPONENT)], nothing),
    ..CardDef::BLANK
};

/// {0} artifact: "When this enters, for each opponent, choose target permanent that player controls."
static ENTERING: CardDef = CardDef {
    name: "Each Opponent Test Entering",
    has_cost: true,
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[triggered(cantrip_mechanics::triggers::THIS_ENTERS, nothing, "When this enters, for each opponent, choose target permanent that player controls.")
        .targets(&[target(permanent_of_the_slots_opponent).between(1, TargetSpec::EACH_OPPONENT)])],
    ..CardDef::BLANK
};

/// Your main phase of a three-player game where each of `controllers` has a permanent, and `spell` in your hand.
fn game(spell: &'static CardDef, controllers: &[PlayerId]) -> (Game, ObjectId) {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&STONE, &REQUIRED, &UP_TO_ONE, &ENTERING])));
    let mut g = Game::new(table, &Setup { decks: vec![vec![table.id_of(&STONE); 20]; 3], ..Default::default() });
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    g.state.update_turn(|t| {
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    g.state.frame_push(Frame::new(FrameKind::Priority));
    let mut put = |def: &'static CardDef, owner: PlayerId, zone: Zone| {
        let id = g.state.push_obj(Obj::new(table.id_of(def), owner, zone));
        g.state.zone_push(zone, id);
        id
    };
    for &controller in controllers {
        put(&STONE, controller, Zone::BATTLEFIELD);
    }
    let card = put(spell, YOU, Zone::hand(YOU));
    (g, card)
}

/// Whether `spell` may be cast in that game.
fn castable(spell: &'static CardDef, controllers: &[PlayerId]) -> bool {
    let (mut g, card) = game(spell, controllers);
    let cx = &mut Cx { g: &mut g, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
    priority_options(cx, YOU).iter().any(|option| option.source == Some(card))
}

#[test]
fn a_required_target_for_each_opponent_needs_one_for_every_opponent() {
    assert!(castable(&REQUIRED, &[SECOND, THIRD]));
    assert!(!castable(&REQUIRED, &[YOU, SECOND]), "the third player controls nothing to choose");
    assert!(!castable(&REQUIRED, &[YOU]));
}

#[test]
fn up_to_one_target_for_each_opponent_needs_none() {
    assert!(castable(&UP_TO_ONE, &[SECOND]));
    assert!(castable(&UP_TO_ONE, &[]));
}

/// The first question asked in that game after `ENTERING` was cast and every player passed.
fn asked_as_it_enters(controllers: &[PlayerId]) -> (Game, RequestKind) {
    let (mut g, card) = game(&ENTERING, controllers);
    g.run();
    let r = g.pending().cloned().expect("a question");
    let RequestKind::Priority { options } = &r.kind else { panic!("unexpected {:?}", r.kind) };
    let option = options.iter().find(|o| o.source == Some(card)).expect("the artifact is offered");
    g.answer(r.id, r.player, Answer::Act(Action::of(option))).unwrap();
    loop {
        g.run();
        let r = g.pending().cloned().expect("a question");
        if !matches!(r.kind, RequestKind::Priority { .. }) || g.state.stack.is_empty() {
            return (g, r.kind);
        }
        g.answer(r.id, r.player, Answer::Pass).unwrap();
    }
}

#[test]
fn a_trigger_with_no_target_for_one_opponent_is_removed_before_any_is_asked_for() {
    let (_, asked) = asked_as_it_enters(&[SECOND, SECOND, THIRD, THIRD]);
    assert!(matches!(asked, RequestKind::ChooseTarget { .. }), "{asked:?}");
    // The second player's slot comes first and has two to choose from, but the third player's has none.
    let (g, asked) = asked_as_it_enters(&[SECOND, SECOND]);
    assert!(matches!(asked, RequestKind::Priority { .. }), "{asked:?}");
    assert!(g.state.stack.is_empty());
}

/// A game of `players`, where `UP_TO_ONE` is a spell of yours that targets a permanent of each player after you, and every player controls
/// two: the spell, and the permanents of each.
fn spell_at_each(players: usize) -> (Game, ObjectId, Vec<[Target; 2]>) {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&STONE, &UP_TO_ONE])));
    let mut g = Game::new(table, &Setup { decks: vec![vec![table.id_of(&STONE); 20]; players], ..Default::default() });
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    g.state.frame_push(Frame::new(FrameKind::Resolve { serial: 1 }));
    let mut put = |def: &'static CardDef, owner: PlayerId, zone: Zone| {
        let id = g.state.push_obj(Obj::new(table.id_of(def), owner, zone));
        g.state.zone_push(zone, id);
        id
    };
    let stones: Vec<[Target; 2]> = (0..players as u8).map(|p| [0; 2].map(|_| Target::Object(put(&STONE, PlayerId(p), Zone::BATTLEFIELD)))).collect();
    let spell = put(&UP_TO_ONE, YOU, Zone::STACK);
    g.state.stack_push(stack_item(StackKind::Spell, spell, AbilityRef { card: table.id_of(&UP_TO_ONE), index: u8::MAX }, YOU, &[]));
    let first: Vec<Target> = stones[1..].iter().map(|of| of[0]).collect();
    crate::targets::set_item_targets(&mut cx(&mut g), &first, &vec![0; first.len()]);
    (g, spell, stones)
}

fn cx(g: &mut Game) -> Cx<'_> {
    Cx { g, frame: 0, cursor: 0, mana_source: None, entering: None, lineage: vec![], damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

/// The targets of `spell`, each with the player it is for and whether it is legal.
fn targets_of(g: &Game, spell: ObjectId) -> Vec<(Target, Option<PlayerId>, bool)> {
    let item = g.state.stack.iter().find(|i| i.object == spell).expect("on the stack");
    (0..item.target_count as usize)
        .map(|slot| (g.state.target(item, slot), g.state.slot_player(item, slot), crate::resolve::target_legal(g.cards, &g.state, &g.log, item, slot)))
        .collect()
}

/// Who a target was chosen for is the item's own, whoever controls it or a copy of it, and whoever has left (CR 707.10, 800.4a).
#[test]
fn each_target_keeps_its_player_on_a_copy_and_after_another_left() {
    let fourth = PlayerId(3);
    let (mut g, spell, stones) = spell_at_each(4);
    let chosen = |legal: [bool; 3]| vec![(stones[1][0], Some(SECOND), legal[0]), (stones[2][0], Some(THIRD), legal[1]), (stones[3][0], Some(fourth), legal[2])];
    let copy = ops::copy_spell(&mut cx(&mut g), spell, THIRD, false).unwrap().unwrap();
    assert_eq!(targets_of(&g, spell), chosen([true; 3]));
    assert_eq!(targets_of(&g, copy), chosen([true, false, true]), "the copy's controller is no opponent of its own");
    ops::concede(&mut cx(&mut g), SECOND);
    assert_eq!(targets_of(&g, spell), chosen([false, true, true]));
    assert_eq!(targets_of(&g, copy), chosen([false, false, true]));
}

/// "Change the target" changes every one, each to a permanent of another of its new controller's opponents (CR 115.7a, 109.5): one that
/// would leave another target nowhere to go isn't offered.
#[test]
fn every_target_is_changed_to_one_of_another_opponent_of_the_new_controller() {
    let (mut g, spell, stones) = spell_at_each(3);
    ops::change_spell_controller(&mut cx(&mut g), spell, THIRD);
    assert_eq!(targets_of(&g, spell), [(stones[1][0], Some(SECOND), true), (stones[2][0], Some(THIRD), false)]);
    g.state.update_frame(0, |f| {
        f.answers.push((Some(THIRD), Answer::Targets(vec![stones[0][1]])));
        f.answers.push((Some(THIRD), Answer::Targets(vec![stones[1][1]])));
    });
    ops::change_target(&mut cx(&mut g), Target::Object(spell), THIRD, ops::NewTarget::Any).unwrap();
    assert_eq!(targets_of(&g, spell), [(stones[0][1], Some(YOU), true), (stones[1][1], Some(SECOND), true)]);
}

/// A copy's target for its own controller may become one of an opponent who has none, and only of such a one (CR 707.10c, 115.7e).
#[test]
fn a_copys_target_for_its_controller_is_offered_what_an_opponent_without_one_controls() {
    let (mut g, spell, stones) = spell_at_each(3);
    g.state.update_frame(0, |f| f.answers.push((Some(THIRD), Answer::Targets(vec![]))));
    let _ = ops::copy_spell(&mut cx(&mut g), spell, THIRD, true);
    let request = g.state.agenda[0].pending.as_ref().expect("the second target is asked about");
    let RequestKind::ChooseTarget { candidates, slot_player, .. } = &request.kind else { panic!("unexpected {:?}", request.kind) };
    assert_eq!((&candidates[..], *slot_player), (&stones[0][..], Some(YOU)));
}

/// "Change a target to [this]" (CR 115.7b): only a target that could be for the player who controls it, which no other target is for.
#[test]
fn one_target_is_changed_to_an_opponents_permanent_only_where_no_other_is_for_that_opponent() {
    let (mut g, spell, stones) = spell_at_each(3);
    ops::change_spell_controller(&mut cx(&mut g), spell, THIRD);
    let object = |t: Target| t.object().expect("a stone");
    // The second player's other permanent: the target for the second player alone can become it.
    ops::change_a_target_to(&mut cx(&mut g), Target::Object(spell), object(stones[1][1]), THIRD).unwrap();
    assert_eq!(targets_of(&g, spell), [(stones[1][1], Some(SECOND), true), (stones[2][0], Some(THIRD), false)]);
    // One of the new controller's own is a target for no opponent of theirs.
    ops::change_a_target_to(&mut cx(&mut g), Target::Object(spell), object(stones[2][1]), THIRD).unwrap();
    assert_eq!(targets_of(&g, spell), [(stones[1][1], Some(SECOND), true), (stones[2][0], Some(THIRD), false)]);
    // The first player has no target, so either may become theirs: the one that was the new controller's does.
    g.state.update_frame(0, |f| f.answers.push((Some(THIRD), Answer::Targets(vec![stones[2][0]]))));
    ops::change_a_target_to(&mut cx(&mut g), Target::Object(spell), object(stones[0][0]), THIRD).unwrap();
    assert_eq!(targets_of(&g, spell), [(stones[1][1], Some(SECOND), true), (stones[0][0], Some(YOU), true)]);
}

/// "The copy targets that" (CR 707.10e) of a spell with one target, which was for the copier: what an opponent of theirs controls, never
/// their own; and a copy of that copy keeps the player its target is for.
#[test]
fn a_copy_that_targets_something_else_has_it_for_the_opponent_who_controls_it() {
    let (mut g, spell, stones) = spell_at_each(3);
    crate::targets::set_item_targets(&mut cx(&mut g), &[Target::None, stones[2][0]], &[0, 0]);
    assert_eq!(ops::copy_spell_targeting(&mut cx(&mut g), spell, THIRD, stones[2][1]).unwrap(), None);
    let copy = ops::copy_spell_targeting(&mut cx(&mut g), spell, THIRD, stones[0][0]).unwrap().expect("a copy");
    assert_eq!(targets_of(&g, copy)[1], (stones[0][0], Some(YOU), true));
    assert_eq!((targets_of(&g, copy)[0].0, targets_of(&g, copy).len()), (Target::None, 2), "the target not chosen stays so");
    let again = ops::copy_spell(&mut cx(&mut g), copy, SECOND, false).unwrap().unwrap();
    assert_eq!(targets_of(&g, again)[1], (stones[0][0], Some(YOU), true));
}
