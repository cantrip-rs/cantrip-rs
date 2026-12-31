//! A way of casting that gives the spell targets of its own (`WayDef::targets`), over a test card with cleave (CR 702.148a): what the
//! words in square brackets kept out may be targeted by the spell cast that way and by no other, from the announcement (CR 601.2c)
//! to the check as it resolves (CR 608.2b), and by a copy of it (CR 707.10).

use crate::cast::ways::face_cost_labels;
use crate::{Cx, Game, Setup, ops};
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

static FIELD: CardDef = CardDef { name: "Way Targets Test Field", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

static BEAST: CardDef =
    CardDef { name: "Way Targets Test Beast", types: TypeSet::of(&[CardType::Creature]), power: Some(2), toughness: Some(2), ..CardDef::BLANK };

fn creature(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if q.is_on_battlefield(id) && q.chars(id).is(CardType::Creature))
}

fn creature_you_control(q: &dyn Query, a: &Asker, t: Target) -> bool {
    creature(q, a, t) && matches!(t, Target::Object(id) if q.state().obj(id).controller == a.controller)
}

/// "Return target creature [you control] to its owner's hand." for {1}, or cleaved for {2}.
static RETURN: CardDef = CardDef {
    name: "Way Targets Test Return",
    cost: mana("{1}"),
    types: TypeSet::of(&[CardType::Sorcery]),
    spell: spell(&[target(creature_you_control)], |g, item| {
        if let Target::Object(id) = item.target(0) {
            g.return_to_hand(&[id]);
        }
        Ok(())
    }),
    ways: &[way(Cost::mana(mana("{2}")), ZoneKind::Hand, "Cleave {2}").targets(&[target(creature)])],
    ..CardDef::BLANK
};

fn cx(game: &mut Game) -> Cx<'_> {
    Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

/// The engine as a copy of the test card resolves under your control: an effect that may let you cast a card (CR 608.2g).
fn resolving(g: &mut Game) -> Cx<'_> {
    let caster = put(g, &RETURN, YOU, Zone::STACK);
    let ability = AbilityRef { card: g.cards.id_of(&RETURN), index: 0 };
    g.state.stack_push(crate::actions::stack_item(StackKind::Spell, caster, ability, YOU, &[]));
    let serial = g.state.stack.last().expect("the caster").serial;
    g.state.frame_push(Frame::new(FrameKind::Resolve { serial }));
    let frame = g.state.agenda.len() - 1;
    Cx { frame, ..cx(g) }
}

fn game() -> Game {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FIELD, &BEAST, &RETURN])));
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

/// The option to cast `card` by way `index` (1 its cleave cost, 0 its mana cost), if it is offered.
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

fn returned(g: &Game, creature: ObjectId) -> bool {
    !crate::layers::live(&g.state, creature)
}

/// CR 601.2b-c: the way is chosen before the targets, so with an opponent's creature alone the spell is offered for its cleave cost and
/// not for its mana cost, and with none for neither.
#[test]
fn each_way_is_offered_by_its_own_targets() {
    let mut g = game();
    let card = put(&mut g, &RETURN, YOU, Zone::hand(YOU));
    assert!(offered(&mut g, card, 0).is_none() && offered(&mut g, card, 1).is_none(), "no creature");
    let theirs = put(&mut g, &BEAST, THEM, Zone::BATTLEFIELD);
    ask_again(&mut g);
    assert!(offered(&mut g, card, 0).is_none(), "the bracketed words are there");
    assert!(offered(&mut g, card, 1).is_some(), "and here they are not");
    let mine = put(&mut g, &BEAST, YOU, Zone::BATTLEFIELD);
    ask_again(&mut g);
    assert_eq!(offered(&mut g, card, 0).expect("your creature").target_candidates, [Target::Object(mine)]);
    let option = offered(&mut g, card, 1).expect("either creature");
    let r = next(&mut g);
    answer(&mut g, &r, Answer::Act(Action::of(&option)));
    let r = next(&mut g);
    let RequestKind::ChooseTarget { candidates, .. } = &r.kind else { panic!("the target is asked, not {:?}", r.kind) };
    assert_eq!(*candidates, [theirs, mine].map(Target::Object));
}

/// CR 608.2b: the target is judged by the text the spell has: cleaved, an opponent's creature is still a legal target; for its mana
/// cost, one that an opponent has gained control of no longer is.
#[test]
fn the_target_is_judged_on_resolution_by_the_ways_words() {
    for (way, stays_yours, goes) in [(1, false, true), (0, false, false), (0, true, true)] {
        let mut g = game();
        let card = put(&mut g, &RETURN, YOU, Zone::hand(YOU));
        let beast = put(&mut g, &BEAST, YOU, Zone::BATTLEFIELD);
        cast(&mut g, card, way, &[beast]);
        ask_again(&mut g);
        if !stays_yours {
            g.state.update_obj(beast, |o| o.controller = THEM);
        }
        resolve_all(&mut g);
        assert_eq!(returned(&g, beast), goes, "way {way}, still yours: {stays_yours}");
    }
}

/// CR 707.10: a copy of the cleaved spell has its text, so its target may be an opponent's creature too.
#[test]
fn a_copy_of_the_cleaved_spell_keeps_the_wider_target() {
    let mut g = game();
    let card = put(&mut g, &RETURN, YOU, Zone::hand(YOU));
    let theirs = put(&mut g, &BEAST, THEM, Zone::BATTLEFIELD);
    let spell = cast(&mut g, card, 1, &[theirs]).object;
    ask_again(&mut g);
    ops::copy_spell(&mut cx(&mut g), spell, YOU, false).expect("nothing is asked").expect("it is copied");
    let r = next(&mut g);
    answer(&mut g, &r, Answer::Pass);
    let r = next(&mut g);
    answer(&mut g, &r, Answer::Pass);
    g.run();
    assert_eq!(g.state.stack.len(), 1, "the copy has resolved and the spell has not");
    assert!(returned(&g, theirs));
}

/// CR 608.2g, 118.9: a card cast for its own costs as an effect resolves is judged way by way too.
#[test]
fn an_effect_that_casts_the_card_offers_the_way_whose_targets_are_there() {
    for (theirs, yours, costs) in [(false, false, 0), (true, false, 1), (true, true, 2)] {
        let mut g = game();
        let card = put(&mut g, &RETURN, YOU, Zone::exile(YOU));
        for owner in [(theirs, THEM), (yours, YOU)].iter().filter(|(there, _)| *there).map(|&(_, owner)| owner) {
            put(&mut g, &BEAST, owner, Zone::BATTLEFIELD);
        }
        let labels = face_cost_labels(&mut resolving(&mut g), card, YOU, 0);
        assert_eq!(labels.len(), costs, "an opponent's creature: {theirs}, yours: {yours}: {labels:?}");
    }
}
