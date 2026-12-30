//! "Triggered abilities you control can't cause you to sacrifice or exile creature tokens you control" (The Master, Multiplied):
//! `CardDef::triggered_cause_bans` (CR 101.2), over test cards. It stops the sacrifice and every verb that exiles, whatever
//! the move is called, only while a triggered ability of that player's resolves, and only for the permanents it names.
use super::*;
use crate::actions::stack_item;
use crate::Game as RulesGame;
use cantrip_api::Game as Verbs;

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

static MASTER: CardDef = CardDef {
    name: "Cause ban master",
    types: TypeSet::of(&[CardType::Enchantment]),
    triggered_cause_bans: &[|q, me, player, id| player == me.controller && q.controller(id) == player && q.obj(id).token && q.chars(id).is(CardType::Creature)],
    ..CardDef::BLANK
};
static BEAR: CardDef = CardDef { name: "Cause ban bear", types: TypeSet::of(&[CardType::Creature]), power: Some(2), toughness: Some(2), ..CardDef::BLANK };
static ROCK: CardDef = CardDef { name: "Cause ban rock", types: TypeSet::of(&[CardType::Artifact]), ..CardDef::BLANK };

/// No triggered ability is really put on the stack from its text: `resolving` puts one there.
fn game() -> RulesGame {
    let cards: &'static CardTable = Box::leak(Box::new(CardTable::new([&MASTER, &BEAR, &ROCK])));
    let mut g = RulesGame::new(cards, &crate::Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    g.state.frame_push(Frame::new(FrameKind::Priority));
    g
}

fn put(g: &mut RulesGame, card: &'static CardDef, controller: PlayerId, token: bool) -> ObjectId {
    let id = g.state.push_obj(Obj::new(g.cards.id_of(card), controller, Zone::BATTLEFIELD));
    let timestamp = g.state.timestamp();
    g.state.update_obj(id, |o| {
        o.timestamp = timestamp;
        o.token = token;
    });
    g.state.zone_push(Zone::BATTLEFIELD, id);
    g.state.see_statics();
    id
}

/// An ability of `kind` that `controller` controls, resolving: the frame its instructions run in.
fn resolving(g: &mut RulesGame, kind: StackKind, controller: PlayerId) -> usize {
    let source = put(g, &ROCK, controller, false);
    let card = g.state.obj(source).card;
    let item = stack_item(kind, source, AbilityRef { card, index: 0 }, controller, &[]);
    g.state.stack_push(item);
    let serial = g.state.stack.last().expect("the ability").serial;
    g.state.frame_push(Frame::new(FrameKind::Resolve { serial }));
    g.state.agenda.len() - 1
}

fn cx(g: &mut RulesGame, frame: usize) -> Cx<'_> {
    Cx { g, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

fn there(g: &RulesGame, id: ObjectId) -> bool {
    g.state.battlefield().contains(&id)
}

type Verb = fn(&mut Cx, ObjectId);
/// Every way card code sacrifices or exiles a permanent.
const VERBS: [(&str, Verb); 7] = [
    ("sacrifice", |cx, id| drop(Verbs::sacrifice(cx, YOU, &[id]))),
    ("exile", |cx, id| _ = Verbs::exile(cx, id)),
    ("exile_all", |cx, id| drop(Verbs::exile_all(cx, &[id]))),
    ("move_to exile", |cx, id| _ = Verbs::move_to(cx, id, Zone::exile(YOU))),
    ("move_together", |cx, id| drop(Verbs::move_together(cx, &[(id, Zone::exile(YOU))], MoveReason::Exile))),
    ("exile_face_down", |cx, id| drop(Verbs::exile_face_down(cx, &[id], None))),
    ("exile_with", |cx, id| {
        let by = Linked { object: id, text: cx.g.state.obj(id).card, acquired: Acquired::OWN };
        drop(ops::exile_with(cx, &[id], by, false));
    }),
];

fn stays(verb: Verb, kind: StackKind, by: PlayerId, card: &'static CardDef, token: bool, banned: bool) -> bool {
    let mut g = game();
    if banned {
        put(&mut g, &MASTER, YOU, false);
    }
    let id = put(&mut g, card, YOU, token);
    let frame = resolving(&mut g, kind, by);
    verb(&mut cx(&mut g, frame), id);
    there(&g, id)
}

#[test]
fn your_triggered_ability_neither_sacrifices_nor_exiles_your_creature_token() {
    for (name, verb) in VERBS {
        assert!(stays(verb, StackKind::Triggered, YOU, &BEAR, true, true), "{name}");
        assert!(!stays(verb, StackKind::Triggered, YOU, &BEAR, true, false), "{name}: with no such rule it goes");
    }
}

#[test]
fn what_the_rule_does_not_name_goes() {
    for (name, verb) in VERBS {
        assert!(!stays(verb, StackKind::Triggered, YOU, &BEAR, false, true), "{name}: a creature that is no token");
        assert!(!stays(verb, StackKind::Triggered, YOU, &ROCK, true, true), "{name}: a token that is no creature");
        assert!(!stays(verb, StackKind::Activated, YOU, &BEAR, true, true), "{name}: an activated ability");
        assert!(!stays(verb, StackKind::Triggered, THEM, &BEAR, true, true), "{name}: another player's triggered ability");
    }
}

/// Any other move is no exile (CR 701.13a): the token leaves for a hand, and ceases to exist there.
#[test]
fn a_return_to_hand_is_no_exile() {
    let mut g = game();
    put(&mut g, &MASTER, YOU, false);
    let bear = put(&mut g, &BEAR, YOU, true);
    let frame = resolving(&mut g, StackKind::Triggered, YOU);
    Verbs::return_to_hand(&mut cx(&mut g, frame), &[bear]);
    assert!(!there(&g, bear));
}

/// What a replacement effect or a mana ability does in the middle of the ability is its own doing (CR 609.1, 614.1a).
#[test]
fn a_replacement_effect_in_the_middle_is_no_triggered_ability() {
    let mut g = game();
    put(&mut g, &MASTER, YOU, false);
    let bear = put(&mut g, &BEAR, YOU, true);
    let frame = resolving(&mut g, StackKind::Triggered, YOU);
    let mut cx = cx(&mut g, frame);
    cx.doer = Some(YOU);
    Verbs::exile_all(&mut cx, &[bear]);
    assert!(!there(&g, bear));
}

/// A source that lost its abilities makes no such rule (CR 613.1f).
#[test]
fn a_source_without_abilities_bans_nothing() {
    let mut g = game();
    let master = put(&mut g, &MASTER, YOU, false);
    let bear = put(&mut g, &BEAR, YOU, true);
    let frame = resolving(&mut g, StackKind::Triggered, YOU);
    let mut cx = cx(&mut g, frame);
    Verbs::add_effect(&mut cx, master, master, EffectKind::LoseAllAbilities, Duration::EndOfTurn);
    Verbs::exile_all(&mut cx, &[bear]);
    assert!(!there(&g, bear));
}
