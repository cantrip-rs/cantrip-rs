//! "As this becomes attached to a creature, ..." (`CardDef::as_attached`, CR 614.1c's kind) as the core applies it, over test
//! cards: by whatever attaches it, or as it enters attached, before anything is told of it; not where it already is (CR
//! 701.3b), nor when it has lost its abilities; and with a question, within what attaches it.

use crate::{Cx, Game, Setup, ops};
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

/// "As this Equipment becomes attached to a creature, you gain 1 life and put a charge counter on that creature."
fn a_life_and_a_counter(g: &mut dyn cantrip_api::Game, asker: &Asker, host: ObjectId) -> Result<(), Suspend> {
    g.gain_life(asker.controller, 1);
    g.add_counters(host, CounterKind::Charge, 1);
    Ok(())
}
static BLADE: CardDef = CardDef {
    name: "Attach Test Blade",
    types: TypeSet::of(&[CardType::Artifact]),
    subtypes: SubtypeSet::of(&[Subtype::Equipment]),
    as_attached: Some(a_life_and_a_counter),
    ..CardDef::BLANK
};

/// "As this Equipment becomes attached to a creature, choose one or two.": as many counters on the creature as chosen.
fn one_or_two(g: &mut dyn cantrip_api::Game, asker: &Asker, host: ObjectId) -> Result<(), Suspend> {
    let card = g.card_id(&ASKER);
    let ask = RequestKind::ChooseModes {
        source: asker.source,
        modes: vec![Label::Option(card, 0), Label::Option(card, 1)],
        eligible: vec![0, 1],
        count: 1,
        at_most: 0,
        affordable: Vec::new(),
        additional_cost: false,
        repeat: false,
        pawprints: Vec::new(),
    };
    let answer = g.ask(asker.controller, ask)?;
    let Answer::Modes(chosen) = answer else { unreachable!("modes are chosen") };
    g.add_counters(host, CounterKind::Charge, 1 + i32::from(chosen[0]));
    Ok(())
}
static ASKER: CardDef = CardDef {
    name: "Attach Test Asker",
    types: TypeSet::of(&[CardType::Artifact]),
    subtypes: SubtypeSet::of(&[Subtype::Equipment]),
    labels: &["one", "two"],
    as_attached: Some(one_or_two),
    ..CardDef::BLANK
};

static BEAR: CardDef = CardDef { name: "Attach Test Bear", types: TypeSet::of(&[CardType::Creature]), power: Some(2), toughness: Some(2), ..CardDef::BLANK };
static FILLER: CardDef = CardDef { name: "Attach Test Filler", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

fn artifact(_: &dyn LayerQuery, _: ObjectId, _: ObjectId, c: &Chars) -> bool {
    c.is(CardType::Artifact)
}
/// "All artifacts lose all abilities."
static HUMBLER: CardDef = CardDef {
    name: "Attach Test Humbler",
    types: TypeSet::of(&[CardType::Enchantment]),
    statics: &[loses_all_abilities(artifact, "")],
    ..CardDef::BLANK
};

/// "Attach each Equipment to the first creature. You gain 1 life."
fn arm(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    let all = g.state().battlefield().to_vec();
    let host = all.iter().copied().find(|&id| g.chars(id).is(CardType::Creature)).expect("a creature");
    let attaching: Vec<(ObjectId, ObjectId)> = all.into_iter().filter(|&id| g.chars(id).has_subtype(Subtype::Equipment)).map(|id| (id, host)).collect();
    g.attach_all(&attaching);
    g.gain_life(item.controller, 1);
    Ok(())
}
static ARM: CardDef = CardDef { name: "Attach Test Arm", types: TypeSet::of(&[CardType::Sorcery]), spell: spell(&[], arm), ..CardDef::BLANK };

/// Your main phase with priority and an empty stack.
fn game() -> Game {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, &BLADE, &ASKER, &BEAR, &HUMBLER, &ARM])));
    let deck = || vec![table.id_of(&FILLER); 20];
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
    g
}

fn put(g: &mut Game, def: &'static CardDef, zone: Zone) -> ObjectId {
    let id = g.state.push_obj(Obj::new(g.cards.id_of(def), YOU, zone));
    g.state.zone_push(zone, id);
    g.state.see_statics();
    id
}

fn cx(game: &mut Game) -> Cx<'_> {
    Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

fn charges(g: &Game, id: ObjectId) -> i32 {
    g.state.obj(id).counters(CounterKind::Charge)
}

fn next(g: &mut Game) -> Request {
    g.run();
    g.pending().cloned().expect("a question")
}

/// Applied each time it becomes attached to a creature, that creature told to it, before the event that it is attached; not
/// for being attached to what it is already on (CR 701.3b).
#[test]
fn it_is_applied_each_time_it_becomes_attached_before_that_is_seen() {
    let mut g = game();
    let blade = put(&mut g, &BLADE, Zone::BATTLEFIELD);
    let (first, second) = (put(&mut g, &BEAR, Zone::BATTLEFIELD), put(&mut g, &BEAR, Zone::BATTLEFIELD));
    let life = g.state.player(YOU).life;
    assert!(ops::attach(&mut cx(&mut g), blade, first));
    assert_eq!((charges(&g, first), charges(&g, second)), (1, 0));
    let counter = g.log.iter().position(|r| matches!(r.event, Event::LifeChange { .. })).expect("the life");
    let attached = g.log.iter().position(|r| matches!(r.event, Event::Attached { attachment, .. } if attachment == blade)).expect("attached");
    assert!(counter < attached);
    assert!(!ops::attach(&mut cx(&mut g), blade, first));
    assert_eq!(charges(&g, first), 1, "it was already there");
    assert!(ops::attach(&mut cx(&mut g), blade, second));
    assert_eq!((charges(&g, first), charges(&g, second)), (1, 1));
    assert_eq!(g.state.player(YOU).life, life + 2);
}

/// "You" is the Equipment's controller as it becomes attached (CR 109.5), whoever owns it.
#[test]
fn its_controller_is_you() {
    let mut g = game();
    let blade = put(&mut g, &BLADE, Zone::BATTLEFIELD);
    let bear = put(&mut g, &BEAR, Zone::BATTLEFIELD);
    let (mine, theirs) = (g.state.player(YOU).life, g.state.player(THEM).life);
    let mut cx = cx(&mut g);
    cantrip_api::Game::add_effect(&mut cx, blade, blade, EffectKind::Control(THEM), Duration::EndOfTurn);
    assert!(ops::attach(&mut cx, blade, bear));
    assert_eq!((g.state.player(YOU).life, g.state.player(THEM).life), (mine, theirs + 1));
}

/// Entering the battlefield attached (CR 301.5e), a card or a token, it becomes attached too; entering unattached, not.
#[test]
fn entering_attached_applies_it() {
    let mut g = game();
    let bear = put(&mut g, &BEAR, Zone::BATTLEFIELD);
    let loose = put(&mut g, &BLADE, Zone::hand(YOU));
    let card = put(&mut g, &BLADE, Zone::hand(YOU));
    let blade = g.cards.id_of(&BLADE);
    let mut cx = cx(&mut g);
    ops::put_onto_battlefield_as(&mut cx, loose, YOU, false, false, ZoneReason::Other, &[]).unwrap();
    assert_eq!(charges(cx.g, bear), 0);
    let entered = cantrip_api::Game::put_onto_battlefield_attached(&mut cx, card, YOU, bear).unwrap().expect("it enters");
    assert_eq!(cx.s().obj(entered).attached_to, Some(bear));
    assert_eq!(charges(cx.g, bear), 1);
    let token = cantrip_api::Game::create_tokens_attached(&mut cx, &[(blade, YOU, cantrip_api::Target::Object(bear))]).unwrap()[0];
    assert_eq!(cx.s().obj(token).attached_to, Some(bear));
    assert_eq!(charges(cx.g, bear), 2);
}

/// An Equipment that has lost all abilities (CR 613.1f) has no such ability to apply.
#[test]
fn one_without_its_abilities_does_nothing() {
    let mut g = game();
    let blade = put(&mut g, &BLADE, Zone::BATTLEFIELD);
    let bear = put(&mut g, &BEAR, Zone::BATTLEFIELD);
    put(&mut g, &HUMBLER, Zone::BATTLEFIELD);
    assert!(ops::attach(&mut cx(&mut g), blade, bear));
    assert_eq!(charges(&g, bear), 0);
}

/// A question is asked within the effect that attaches it, one for each Equipment, and the effect then goes on once.
#[test]
fn its_choice_is_made_within_what_attaches_it() {
    let mut g = game();
    let bear = put(&mut g, &BEAR, Zone::BATTLEFIELD);
    put(&mut g, &ASKER, Zone::BATTLEFIELD);
    put(&mut g, &ASKER, Zone::BATTLEFIELD);
    let life = g.state.player(YOU).life;
    let spell = put(&mut g, &ARM, Zone::STACK);
    let ability = AbilityRef { card: g.cards.id_of(&ARM), index: 0 };
    g.state.stack_push(crate::actions::stack_item(StackKind::Spell, spell, ability, YOU, &[]));
    let mut answers = [0, 1].into_iter();
    while !g.state.stack.is_empty() {
        let r = next(&mut g);
        if matches!(r.kind, RequestKind::Priority { .. }) {
            g.answer(r.id, r.player, Answer::Pass).expect("a legal answer");
        } else {
            assert!(matches!(r.kind, RequestKind::ChooseModes { .. }), "the choice, not {:?}", r.kind);
            assert!(!g.log.iter().any(|r| matches!(r.event, Event::Attached { .. })), "nothing is seen half done");
            g.answer(r.id, r.player, Answer::Modes(vec![answers.next().expect("one choice for each")])).expect("a legal answer");
        }
        g.run();
    }
    assert!(answers.next().is_none(), "both were asked");
    assert_eq!(charges(&g, bear), 3);
    assert_eq!(g.state.player(YOU).life, life + 1);
}

/// Attached together, those of two players ask their controllers in turn order (CR 101.4), whatever order they are named in.
#[test]
fn two_players_choose_in_turn_order() {
    let mut g = game();
    let bear = put(&mut g, &BEAR, Zone::BATTLEFIELD);
    let (theirs, mine) = (put(&mut g, &ASKER, Zone::BATTLEFIELD), put(&mut g, &ASKER, Zone::BATTLEFIELD));
    g.state.update_obj(theirs, |o| (o.owner, o.controller) = (THEM, THEM));
    let spell = put(&mut g, &ARM, Zone::STACK);
    let ability = AbilityRef { card: g.cards.id_of(&ARM), index: 0 };
    g.state.stack_push(crate::actions::stack_item(StackKind::Spell, spell, ability, YOU, &[]));
    let mut asked = Vec::new();
    while !g.state.stack.is_empty() {
        let r = next(&mut g);
        if matches!(r.kind, RequestKind::Priority { .. }) {
            g.answer(r.id, r.player, Answer::Pass).expect("a legal answer");
        } else {
            asked.push(r.player);
            g.answer(r.id, r.player, Answer::Modes(vec![0])).expect("a legal answer");
        }
        g.run();
    }
    assert_eq!(asked, [YOU, THEM]);
    assert_eq!((g.state.obj(theirs).attached_to, g.state.obj(mine).attached_to), (Some(bear), Some(bear)));
}
