//! Awaken (CR 702.113a-b), over test cards: the land target exists only where the awaken cost is paid, stands after the spell's own
//! targets, is needed for that cast alone, and is judged by itself as the spell resolves (CR 608.2b).

use crate::{Cx, Game, Setup, ops};
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

static FIELD: CardDef = CardDef { name: "Awaken Test Field", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

static BEAST: CardDef =
    CardDef { name: "Awaken Test Beast", types: TypeSet::of(&[CardType::Creature]), power: Some(2), toughness: Some(2), ..CardDef::BLANK };

/// Marks each target still legal: one +1/+1 counter for the first slot, two for the second.
fn mark(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    for slot in 0..item.target_count as usize {
        if g.target_legal(item, slot)
            && let Target::Object(id) = item.target(slot)
        {
            g.add_counters(id, CounterKind::PlusOne, slot as i32 + 1);
        }
    }
    Ok(())
}

fn creature(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if q.is_on_battlefield(id) && q.chars(id).is(CardType::Creature))
}

const AWAKEN: WayDef = way(Cost::mana(mana("{2}")), ZoneKind::Hand, "Awaken 1\u{2014}{2}").kind(WayKind::Awaken);

/// A {1} sorcery with no target of its own.
static BARE: CardDef = CardDef {
    name: "Awaken Test Bare",
    cost: mana("{1}"),
    types: TypeSet::of(&[CardType::Sorcery]),
    spell: spell(&[], mark),
    ways: &[AWAKEN],
    ..CardDef::BLANK
};

/// A {1} sorcery with "target creature".
static AIMED: CardDef = CardDef { name: "Awaken Test Aimed", spell: spell(&[target(creature)], mark), ..BARE };

fn cx(game: &mut Game) -> Cx<'_> {
    Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

fn game() -> Game {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FIELD, &BEAST, &BARE, &AIMED])));
    let deck = || vec![table.id_of(&FIELD); 20];
    let mut g = Game::new(table, &Setup { decks: vec![deck(), deck()], ..Default::default() });
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    g.state.update_turn(|t| {
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    g.state.frame_push(Frame::new(FrameKind::Priority));
    let source = g.state.zone(Zone::library(YOU))[0];
    g.state.add_mana(YOU, Mana::C, 2, source, None, ManaLasts::Step, false);
    g
}

fn put(g: &mut Game, def: &'static CardDef, owner: PlayerId, zone: Zone) -> ObjectId {
    let id = g.state.push_obj(Obj::new(g.cards.id_of(def), owner, zone));
    g.state.zone_push(zone, id);
    id
}

fn next(g: &mut Game) -> Request {
    g.run();
    g.pending().cloned().expect("a question")
}

/// Withdraws the question that waits, so that what a test changes by hand is there when it is asked again.
fn ask_again(g: &mut Game) {
    let at = g.state.agenda.len() - 1;
    g.state.update_frame(at, |f| f.pending = None);
}

fn answer(g: &mut Game, r: &Request, a: Answer) {
    g.answer(r.id, r.player, a).expect("a legal answer");
}

/// The option to cast `card` by way `index` (1 its awaken cost, 0 its mana cost), if it is offered.
fn offered(g: &mut Game, card: ObjectId, index: u8) -> Option<ActionOption> {
    match next(g).kind {
        RequestKind::Priority { options } => options
            .into_iter()
            .filter(|o| crate::actions::looks(g, YOU, o))
            .find(|o| o.kind == ActionKind::CastSpell && o.source == Some(card) && o.index == index),
        other => panic!("expected priority, got {other:?}"),
    }
}

/// Casts `card` by way `index`, its targets `targets` in slot order. Each is checked to be a candidate where the engine asks.
fn cast(g: &mut Game, card: ObjectId, index: u8, targets: &[ObjectId]) -> StackItem {
    let option = offered(g, card, index).expect("the cast is offered");
    let r = next(g);
    let mut act = Action::of(&option);
    if index == 0 {
        act.targets = targets.iter().map(|&t| Target::Object(t)).collect();
    }
    answer(g, &r, Answer::Act(act));
    let mut left = targets.iter();
    loop {
        let r = next(g);
        match &r.kind {
            RequestKind::ChooseTarget { .. } => {
                let t = *left.next().expect("no more slots than targets");
                answer(g, &r, Answer::Targets(vec![Target::Object(t)]));
            }
            RequestKind::PayCosts { options, .. } => {
                let pay = options.iter().find(|o| matches!(o.kind, ActionKind::ConfirmCasting | ActionKind::AssignMana)).expect("the pool pays").clone();
                answer(g, &r, Answer::Act(Action::of(&pay)));
            }
            _ => break,
        }
    }
    let item = *g.state.stack.last().expect("the spell");
    assert_eq!(g.state.targets(&item).iter().map(|t| t.object().unwrap()).collect::<Vec<_>>(), targets, "its targets, slot by slot");
    item
}

fn resolve_all(g: &mut Game) {
    while !g.state.stack.is_empty() {
        let r = next(g);
        answer(g, &r, Answer::Pass);
    }
    g.run();
}

fn marks(g: &Game, id: ObjectId) -> i32 {
    g.state.obj(id).counters(CounterKind::PlusOne)
}

/// CR 702.113b, 601.2c: the awaken cost needs a land its caster controls to target; the mana cost needs none.
#[test]
fn the_awaken_cost_is_offered_only_with_a_land_you_control() {
    let mut g = game();
    let card = put(&mut g, &BARE, YOU, Zone::hand(YOU));
    put(&mut g, &FIELD, THEM, Zone::BATTLEFIELD);
    put(&mut g, &BEAST, YOU, Zone::BATTLEFIELD);
    assert!(offered(&mut g, card, 1).is_none(), "an opponent's land and your creature are no land you control");
    let item = cast(&mut g, card, 0, &[]);
    assert_eq!(item.target_count, 0, "cast for its mana cost it has no land target");

    let mut g = game();
    let card = put(&mut g, &BARE, YOU, Zone::hand(YOU));
    let field = put(&mut g, &FIELD, YOU, Zone::BATTLEFIELD);
    put(&mut g, &FIELD, YOU, Zone::BATTLEFIELD);
    cast(&mut g, card, 1, &[field]);
    assert_eq!(g.state.player(YOU).pool.total(), 0, "it cost exactly {{2}}");
    resolve_all(&mut g);
    assert_eq!(marks(&g, field), 1);
}

/// CR 702.113b: with a target of its own the spell needs both, asked in the order of its text, the land only of the lands you control.
#[test]
fn the_land_is_a_second_target_after_the_spells_own() {
    let mut g = game();
    let card = put(&mut g, &AIMED, YOU, Zone::hand(YOU));
    let field = put(&mut g, &FIELD, YOU, Zone::BATTLEFIELD);
    let other = put(&mut g, &FIELD, YOU, Zone::BATTLEFIELD);
    let theirs = put(&mut g, &FIELD, THEM, Zone::BATTLEFIELD);
    assert!(offered(&mut g, card, 1).is_none(), "no creature to target");
    let beast = put(&mut g, &BEAST, THEM, Zone::BATTLEFIELD);
    let second = put(&mut g, &BEAST, THEM, Zone::BATTLEFIELD);
    ask_again(&mut g);
    let option = offered(&mut g, card, 1).expect("a creature and a land");
    let r = next(&mut g);
    answer(&mut g, &r, Answer::Act(Action::of(&option)));
    let r = next(&mut g);
    let RequestKind::ChooseTarget { candidates, .. } = &r.kind else { panic!("the creature is asked, not {:?}", r.kind) };
    assert_eq!(*candidates, [beast, second].map(Target::Object));
    answer(&mut g, &r, Answer::Targets(vec![Target::Object(beast)]));
    let r = next(&mut g);
    let RequestKind::ChooseTarget { candidates, .. } = &r.kind else { panic!("the land is asked, not {:?}", r.kind) };
    assert_eq!(*candidates, [field, other].map(Target::Object), "not {theirs:?}");
}

/// CR 608.2b: each target is judged by itself, and the spell doesn't resolve only when both are illegal.
#[test]
fn each_target_is_judged_by_itself_on_resolution() {
    for (beast_leaves, field_leaves) in [(false, false), (true, false), (false, true), (true, true)] {
        let mut g = game();
        let card = put(&mut g, &AIMED, YOU, Zone::hand(YOU));
        let field = put(&mut g, &FIELD, YOU, Zone::BATTLEFIELD);
        let beast = put(&mut g, &BEAST, THEM, Zone::BATTLEFIELD);
        cast(&mut g, card, 1, &[beast, field]);
        ask_again(&mut g);
        if beast_leaves {
            // No longer a creature.
            let values = Copiable::of(g.cards.id_of(&FIELD));
            g.state.update_obj(beast, |o| o.copy = Some(values));
        }
        if field_leaves {
            // No longer a land.
            let values = Copiable::of(g.cards.id_of(&BEAST));
            g.state.update_obj(field, |o| o.copy = Some(values));
        }
        resolve_all(&mut g);
        assert_eq!(marks(&g, beast), i32::from(!beast_leaves), "the creature, {beast_leaves} {field_leaves}");
        assert_eq!(marks(&g, field), if field_leaves { 0 } else { 2 }, "the land, {beast_leaves} {field_leaves}");
    }
}

/// CR 707.10: a copy of a spell cast for its awaken cost has the land target too, and one of a spell that was not has none.
#[test]
fn a_copy_has_the_land_target_if_the_spell_was_awakened() {
    for (way, targets) in [(1, 2), (0, 1)] {
        let mut g = game();
        let card = put(&mut g, &AIMED, YOU, Zone::hand(YOU));
        let field = put(&mut g, &FIELD, YOU, Zone::BATTLEFIELD);
        let beast = put(&mut g, &BEAST, THEM, Zone::BATTLEFIELD);
        let spell = cast(&mut g, card, way, &[beast, field][..targets]).object;
        ask_again(&mut g);
        ops::copy_spell(&mut cx(&mut g), spell, YOU, false).expect("nothing is asked").expect("it is copied");
        resolve_all(&mut g);
        assert_eq!(marks(&g, beast), 2, "the spell and its copy");
        assert_eq!(marks(&g, field), if way == 1 { 4 } else { 0 });
    }
}
