//! "An effect may instruct a player to search a library for one or more cards more than once before instructing a player to
//! shuffle that library. This is the same as a single instruction for that player to search that library for all those cards.
//! The player searches that library only once." (CR 701.23h, `Cx::search_goes_on`.) Every search instruction calls
//! `Game::searching`; the engine records one `Event::Searched` for all of one effect's searches of one library by one player
//! until that library is shuffled. Over test cards: a sorcery of YOU's resolving, and an artifact's activated ability resolving
//! twice, one activation after the other.

use crate::actions::stack_item;
use crate::{Cx, Game, Setup, StateCheck};
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

fn nothing(_: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> {
    Ok(())
}

static SPELL: CardDef = CardDef { name: "Searching Spell", types: TypeSet::of(&[CardType::Sorcery]), spell: spell(&[], nothing), ..CardDef::BLANK };

static RELIC: CardDef = CardDef {
    name: "Searching Relic",
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[ability(cost("{1}"), nothing, "{1}: Search your library.")],
    ..CardDef::BLANK
};

fn game() -> Game {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&SPELL, &RELIC])));
    let mut g = Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    g.state.frame_push(Frame::new(FrameKind::Priority));
    g.state.update_turn(|t| t.number = 1);
    g
}

/// `item` put on the stack and resolving: the frame its card code runs in.
fn resolving(g: &mut Game, mut item: StackItem) -> usize {
    item.since = g.log.len() as u32;
    g.state.stack_push(item);
    let serial = g.state.stack.last().expect("the item").serial;
    g.state.frame_push(Frame::new(FrameKind::Resolve { serial }));
    g.state.agenda.len() - 1
}

/// YOU's sorcery, resolving.
fn spell_resolving(g: &mut Game) -> usize {
    let card = g.cards.id_of(&SPELL);
    let spell = g.state.push_obj(Obj::new(card, YOU, Zone::STACK));
    g.state.zone_push(Zone::STACK, spell);
    resolving(g, stack_item(StackKind::Spell, spell, AbilityRef::spell(card), YOU, &[]))
}

fn cx(g: &mut Game, frame: usize) -> Cx<'_> {
    let cx = Cx { g, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
    let resolving = cx.resolving().map(|item| item.object);
    cx.g.check = StateCheck { depth: 1, resolving, ..StateCheck::NONE };
    cx
}

/// `searcher` searches `library`'s library and finds nothing.
fn search(cx: &mut Cx, searcher: PlayerId, library: PlayerId) {
    cantrip_api::Game::searching(cx, &[LibrarySearch { searcher, library }], &mut |_| Ok(vec![Vec::new()])).expect("nothing is asked");
}

/// How many searches of `library`'s library by `player` the history holds.
fn searches(g: &Game, player: PlayerId, library: PlayerId) -> usize {
    g.log.iter().filter(|r| matches!(r.event, Event::Searched { player: p, library: l } if p == player && l == library)).count()
}

/// Tempt with Discovery's "search your library ..." and, a sentence later, "search your library ..." again, before "then
/// ... shuffles": one search.
#[test]
fn a_second_search_of_one_library_before_it_is_shuffled_is_the_same_search() {
    let mut g = game();
    let frame = spell_resolving(&mut g);
    let mut cx = cx(&mut g, frame);
    search(&mut cx, YOU, YOU);
    search(&mut cx, YOU, YOU);
    search(&mut cx, YOU, YOU);
    assert_eq!(searches(&g, YOU, YOU), 1, "the player searches that library only once (CR 701.23h)");
}

/// "Before instructing a player to shuffle that library": a search after the shuffle is another search.
#[test]
fn a_search_after_that_library_is_shuffled_is_another_search() {
    let mut g = game();
    let frame = spell_resolving(&mut g);
    let mut cx = cx(&mut g, frame);
    search(&mut cx, YOU, YOU);
    cantrip_api::Game::shuffle(&mut cx, YOU);
    search(&mut cx, YOU, YOU);
    search(&mut cx, YOU, YOU);
    assert_eq!(searches(&g, YOU, YOU), 2);
}

/// The rule is of one player and one library: a search of another library, another player's search of the same one, and a
/// shuffle of another library are their own and part nothing.
#[test]
fn another_library_or_another_searcher_is_its_own_search() {
    let mut g = game();
    let frame = spell_resolving(&mut g);
    let mut cx = cx(&mut g, frame);
    search(&mut cx, YOU, YOU);
    search(&mut cx, YOU, THEM);
    search(&mut cx, THEM, YOU);
    cantrip_api::Game::shuffle(&mut cx, THEM);
    search(&mut cx, YOU, YOU);
    search(&mut cx, THEM, YOU);
    search(&mut cx, YOU, THEM);
    assert_eq!(searches(&g, YOU, YOU), 1, "THEM's library shuffled does not end YOU's search of YOU's");
    assert_eq!(searches(&g, THEM, YOU), 1);
    assert_eq!(searches(&g, YOU, THEM), 2, "THEM's library was shuffled between YOU's two searches of it");
}

/// Two activations of one ability, both on the stack and resolving one after the other, are two effects (CR 701.23h: "an
/// effect"), each its own search, though their events have the same cause and the second was on the stack while the first
/// resolved.
#[test]
fn two_resolutions_of_one_ability_are_two_searches() {
    let mut g = game();
    let card = g.cards.id_of(&RELIC);
    let relic = g.state.push_obj(Obj::new(card, YOU, Zone::BATTLEFIELD));
    g.state.zone_push(Zone::BATTLEFIELD, relic);
    let ability = AbilityRef { card, index: 0 };
    let mut first = stack_item(StackKind::Activated, relic, ability, YOU, &[]);
    first.since = g.log.len() as u32;
    g.state.stack_push(first);
    for round in 0..2 {
        let frame = match round {
            // The second activation, put on the stack above the first, resolves first.
            0 => resolving(&mut g, stack_item(StackKind::Activated, relic, ability, YOU, &[])),
            _ => {
                let serial = g.state.stack.last().expect("the first activation").serial;
                g.state.frame_push(Frame::new(FrameKind::Resolve { serial }));
                g.state.agenda.len() - 1
            }
        };
        let mut cx = cx(&mut g, frame);
        search(&mut cx, YOU, YOU);
        search(&mut cx, YOU, YOU);
        let serial = cx.resolving().expect("resolving").serial;
        cx.record(Event::Resolved { source: relic, ability, serial });
        g.state.stack_pop();
        g.state.frame_remove(frame);
    }
    assert!(g.state.stack.is_empty());
    assert_eq!(searches(&g, YOU, YOU), 2, "one search for each resolution, its second instruction part of its first");
}

/// Only the resolving spell's or ability's own instructions are its effect: a search a replacement effect has a player make
/// in the middle of it is that effect's, and a search with no spell or ability resolving is one of its own.
#[test]
fn a_search_that_is_not_the_resolving_effects_own_is_its_own_search() {
    let mut g = game();
    let frame = spell_resolving(&mut g);
    let mut cx = cx(&mut g, frame);
    search(&mut cx, YOU, YOU);
    cx.g.check.replacement_callback = true;
    search(&mut cx, YOU, YOU);
    cx.g.check.replacement_callback = false;
    assert_eq!(searches(&g, YOU, YOU), 2);
    let priority = g.state.agenda.len() - 2;
    let mut outside = Cx { g: &mut g, frame: priority, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
    search(&mut outside, THEM, THEM);
    search(&mut outside, THEM, THEM);
    assert_eq!(searches(&g, THEM, THEM), 2);
}

/// A player who has left the game searches nothing (CR 800.4a), nor is a library searched that left with its player.
#[test]
fn a_player_who_has_left_searches_nothing_and_their_library_is_not_searched() {
    let mut g = game();
    let frame = spell_resolving(&mut g);
    g.state.update_player(THEM, |p| p.lost = true);
    let mut cx = cx(&mut g, frame);
    search(&mut cx, THEM, THEM);
    search(&mut cx, YOU, THEM);
    search(&mut cx, YOU, YOU);
    assert_eq!((searches(&g, THEM, THEM), searches(&g, YOU, THEM), searches(&g, YOU, YOU)), (0, 0, 1));
}
