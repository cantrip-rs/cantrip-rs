//! Players searching libraries (`Game::searching`, CR 701.23), over test cards: A's sorcery "search your library for a card and put it
//! into your hand" resolving with permanents of B's that say "You control your opponents while they're searching their libraries"
//! and "While an opponent is searching their library, they exile each card they find".

use crate::actions::stack_item;
use crate::{Game, Setup};
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

const A: PlayerId = PlayerId(0);
const B: PlayerId = PlayerId(1);
const C: PlayerId = PlayerId(2);

fn an_opponent(_: &dyn Query, asker: &Asker, searcher: PlayerId) -> bool {
    searcher != asker.controller
}

fn searches_for(g: &mut dyn cantrip_api::Game, item: &StackItem, library: PlayerId) -> Result<(), Suspend> {
    let you = item.controller;
    let found = g.searching(&[LibrarySearch { searcher: you, library }], &mut |g| {
        let cards = if g.may_search(you, library) { g.state().zone(Zone::library(library)).to_vec() } else { Vec::new() };
        let rule = Box::new(Selection::new(Count::Exactly(1)));
        let ask = RequestKind::SearchLibrary { source: item.object, library: cards, rule, destination: SearchDestination::Hand, zones: ZoneKinds::of(&[ZoneKind::Library]) };
        let Answer::Cards(cards) = g.ask(you, ask)? else { return Ok(vec![Vec::new()]) };
        Ok(vec![cards])
    })?;
    let moves: Vec<(ObjectId, Zone)> = found.concat().into_iter().map(|card| (card, Zone::hand(you))).collect();
    g.move_together(&moves, MoveReason::Search);
    Ok(())
}

static CARD_FOUND: CardDef = CardDef { name: "Searching Test Card", types: TypeSet::of(&[CardType::Artifact]), ..CardDef::BLANK };
static TUTOR: CardDef = CardDef { name: "Searching Test Tutor", types: TypeSet::of(&[CardType::Sorcery]), spell: spell(&[], |g, item| searches_for(g, item, item.controller)), ..CardDef::BLANK };
static GRASP: CardDef = CardDef { name: "Searching Test Grasp", spell: spell(&[], |g, item| searches_for(g, item, B)), ..TUTOR };
static CONTROLLER: CardDef = CardDef { name: "Searching Test Controller", types: TypeSet::of(&[CardType::Artifact]), controls_searchers: &[an_opponent], ..CardDef::BLANK };
static EXILER: CardDef = CardDef {
    name: "Searching Test Exiler",
    types: TypeSet::of(&[CardType::Artifact]),
    exiles_found: &[ExilesFound { applies: an_opponent, grant: PlayGrant { lands: true, any_color: true, ..PlayGrant::CAST }, hint: "exiled" }],
    ..CardDef::BLANK
};
static BAN: CardDef = CardDef {
    name: "Searching Test Ban",
    types: TypeSet::of(&[CardType::Artifact]),
    cause_rules: &[|_, _, _, _, kind| !matches!(kind, CauseKind::Search { .. })],
    ..CardDef::BLANK
};

/// "Players can't search libraries this turn.", whose rule a test makes itself (`ban_searches`).
static DOUBT: CardDef = CardDef {
    name: "Searching Test Doubt",
    types: TypeSet::of(&[CardType::Instant]),
    lasting_rules: &[LastingRule { text: "Players can't search libraries this turn.", rule: LastingRuleKind::CantSearch, applies: |_, _, _, _| false }],
    ..CardDef::BLANK
};

/// A game of `players`, each with five cards in their library and seven in their hand, the permanents given on the battlefield under their controllers'
/// control, and A's `spell` about to resolve; the permanents' objects.
fn game(players: usize, permanents: &[(&'static CardDef, PlayerId)], spell: &'static CardDef) -> (Game, Vec<ObjectId>) {
    game_with(players, permanents, spell, |_, _| {})
}

/// `game`, `prepare`d with the permanents' objects before the spell begins to resolve.
fn game_with(players: usize, permanents: &[(&'static CardDef, PlayerId)], spell: &'static CardDef, prepare: impl FnOnce(&mut Game, &[ObjectId])) -> (Game, Vec<ObjectId>) {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&CARD_FOUND, &TUTOR, &GRASP, &CONTROLLER, &EXILER, &BAN, &DOUBT])));
    // Seven cards for the opening hands, which are dealt, so that nobody loses for drawing from an empty library.
    let mut g = Game::new(table, &Setup { decks: vec![vec![table.id_of(&CARD_FOUND); 7]; players], ..Default::default() });
    g.verify = true;
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    for player in (0..players as u8).map(PlayerId) {
        for _ in 0..5 {
            let card = g.state.push_obj(Obj::new(table.id_of(&CARD_FOUND), player, Zone::library(player)));
            g.state.zone_push(Zone::library(player), card);
        }
    }
    let mut put = Vec::new();
    for &(def, controller) in permanents {
        let mut obj = Obj::new(table.id_of(def), controller, Zone::BATTLEFIELD);
        obj.timestamp = g.state.timestamp();
        let id = g.state.push_obj(obj);
        g.state.zone_push(Zone::BATTLEFIELD, id);
        put.push(id);
    }
    prepare(&mut g, &put);
    g.state.update_turn(|t| t.number = 1);
    g.state.frame_push(Frame::new(FrameKind::Priority));
    let card = table.id_of(spell);
    let object = g.state.push_obj(Obj::new(card, A, Zone::STACK));
    g.state.zone_push(Zone::STACK, object);
    let mut item = stack_item(StackKind::Spell, object, AbilityRef::spell(card), A, &[]);
    item.since = g.log.len() as u32;
    g.state.stack_push(item);
    let serial = g.state.stack.last().expect("the spell").serial;
    g.state.frame_push(Frame::new(FrameKind::Resolve { serial }));
    g.run();
    (g, put)
}

/// An effect, from `source`, by which `controller` controls `player` from now on.
fn control(g: &mut Game, source: ObjectId, timestamp: u32, controller: PlayerId, player: PlayerId) {
    let kind = EffectKind::ControlsPlayer(player);
    g.state.effect_push(ContinuousEffect { source, controller, timestamp, affected: source, kind, duration: Duration::Indefinite, words: Words::NONE });
}

/// The rule of `DOUBT` about `about`, made by B, for `duration`.
fn ban_searches(g: &mut Game, about: Target, duration: Duration) {
    let timestamp = g.state.timestamp();
    let kind = EffectKind::LastingRule { card: g.cards.id_of(&DOUBT), index: 0, about, value: 0 };
    g.state.effect_push(ContinuousEffect { source: ObjectId::NONE, controller: B, timestamp, affected: ObjectId::NONE, kind, duration, words: Words::NONE });
}

/// The search asked now, of A: where it says the card goes, and the library's first card.
fn asked(g: &Game) -> (Request, SearchDestination, ObjectId) {
    let request = g.pending().cloned().expect("a question");
    let RequestKind::SearchLibrary { destination, ref library, .. } = request.kind else { panic!("{:?}", request.kind) };
    assert_eq!(request.player, A);
    (request.clone(), destination, library[0])
}

fn find(g: &mut Game) -> ObjectId {
    let (request, _, card) = asked(g);
    g.answer(request.id, A, Answer::Cards(vec![card])).unwrap();
    g.run();
    g.state.obj(card).became.expect("the card found moved")
}

fn controls_of(g: &Game) -> Vec<(PlayerId, PlayerId)> {
    g.log.iter().filter_map(|r| if let Event::PlayerControlled { player, controller } = r.event { Some((player, controller)) } else { None }).collect()
}

fn searching(g: &Game) -> bool {
    g.state.effects.iter().any(|e| e.duration == Duration::WhileSearching)
}

/// The control begins with the search, with the permanent's timestamp (CR 613.7a), waits with the question for its answer, and is
/// over with the search (CR 724.2); going back in the game tree brings it back, and forward ends it again.
#[test]
fn the_control_lasts_as_long_as_the_search_and_goes_back_and_forth_with_the_game() {
    let (mut g, put) = game(2, &[(&CONTROLLER, B)], &TUTOR);
    let (_, destination, _) = asked(&g);
    assert_eq!(destination, SearchDestination::Hand, "nothing exiles what is found");
    assert_eq!((g.state.player_controller(A), g.state.player_controller(B)), (B, B));
    let effect = g.state.effects.iter().find(|e| e.duration == Duration::WhileSearching).copied().expect("the control");
    assert_eq!((effect.source, effect.timestamp, effect.kind), (put[0], g.state.obj(put[0]).timestamp, EffectKind::ControlsPlayer(A)));
    let during = g.checkpoint();
    let found = find(&mut g);
    assert_eq!(g.state.obj(found).zone, Zone::hand(A));
    assert!(!searching(&g) && g.state.player_controller(A) == A);
    assert_eq!(controls_of(&g), [(A, B), (A, A)], "recorded once each, however often the run was redone");
    let after = g.checkpoint();
    g.goto(during);
    assert!(searching(&g) && g.state.player_controller(A) == B);
    assert_eq!(controls_of(&g), [(A, B)]);
    g.goto(after);
    assert!(!searching(&g) && g.state.player_controller(A) == A);
}

/// The question says that what is found is exiled; the card is, the instruction does nothing with it, and the permanent's
/// controller may play it by the permanent's ability, though nobody controls the searcher.
#[test]
fn a_card_found_is_exiled_and_may_be_played_by_the_permanents_controller() {
    let (mut g, put) = game(2, &[(&EXILER, B)], &TUTOR);
    assert_eq!(asked(&g).1, SearchDestination::Exile);
    assert!(!searching(&g) && g.state.player_controller(A) == A);
    let found = find(&mut g);
    assert_eq!(g.state.obj(found).zone, Zone::exile(A));
    assert_eq!(g.state.zone(Zone::hand(A)).len(), 7);
    let [permission] = g.state.permissions[..] else { panic!("one permission, not {:?}", g.state.permissions) };
    assert_eq!((permission.what, permission.player, permission.by.object), (Playable::Card(found), B, put[0]));
    assert!(permission.grant.lands && permission.grant.any_color && permission.grant.expiry == Expiry::Never);
    let searched = g.log.iter().position(|r| matches!(r.event, Event::Searched { .. })).expect("a search");
    let moved = g.log.iter().position(|r| matches!(r.event, Event::ZoneChange { new, .. } if new == found)).expect("a move");
    assert!(searched < moved, "the search is recorded before the cards leave the library (`search_portion`)");
}

/// "Their libraries": a search of another player's library is no search of the searcher's own.
#[test]
fn a_search_of_another_players_library_is_not_touched() {
    let (mut g, _) = game(2, &[(&CONTROLLER, B), (&EXILER, B)], &GRASP);
    assert_eq!(asked(&g).1, SearchDestination::Hand);
    assert!(!searching(&g));
    find(&mut g);
    assert!(g.state.permissions.is_empty() && controls_of(&g).is_empty());
}

/// The permanent's controller is no opponent of theirs.
#[test]
fn the_controllers_own_search_is_not_touched() {
    let (mut g, _) = game(2, &[(&CONTROLLER, A), (&EXILER, A)], &TUTOR);
    assert_eq!(asked(&g).1, SearchDestination::Hand);
    let found = find(&mut g);
    assert_eq!(g.state.obj(found).zone, Zone::hand(A));
    assert!(controls_of(&g).is_empty());
}

/// A search the spell can't cause (CR 101.2) is none: no control, nothing recorded.
#[test]
fn a_search_that_cant_be_made_gives_no_control() {
    let (mut g, _) = game(2, &[(&BAN, B), (&CONTROLLER, B), (&EXILER, B)], &TUTOR);
    let (request, destination, library) = match g.pending().cloned() {
        Some(Request { id, kind: RequestKind::SearchLibrary { destination, library, .. }, .. }) => (id, destination, library),
        other => panic!("{other:?}"),
    };
    assert!(library.is_empty() && destination == SearchDestination::Hand && !searching(&g));
    g.answer(request, A, Answer::Cards(Vec::new())).unwrap();
    g.run();
    assert!(!g.log.iter().any(|r| matches!(r.event, Event::Searched { .. } | Event::PlayerControlled { .. })));
}

/// "Players can't search libraries this turn" (CR 101.2, 611.2c): neither their own nor another's, and as with any search that can't be
/// made there is no control, no exile and nothing recorded.
#[test]
fn a_resolved_ban_stops_the_search_of_any_library() {
    for spell in [&TUTOR, &GRASP] {
        let (g, _) = game_with(2, &[(&CONTROLLER, B), (&EXILER, B)], spell, |g, _| ban_searches(g, Target::None, Duration::EndOfTurn));
        let Some(Request { kind: RequestKind::SearchLibrary { library, destination, .. }, .. }) = g.pending() else { panic!("{:?}", g.pending()) };
        assert!(library.is_empty() && *destination == SearchDestination::Hand && !searching(&g));
        assert!(!g.log.iter().any(|r| matches!(r.event, Event::Searched { .. })));
    }
}

/// A ban on one player leaves the others free, and one about a turn to come says nothing yet.
#[test]
fn a_resolved_ban_holds_for_the_player_named_and_while_it_lasts() {
    for (about, duration, barred) in [
        (Target::Player(A), Duration::EndOfTurn, true),
        (Target::Player(B), Duration::EndOfTurn, false),
        (Target::None, Duration::DuringNextTurnOf(A), false),
    ] {
        let (g, _) = game_with(2, &[], &TUTOR, |g, _| ban_searches(g, about, duration));
        let Some(Request { kind: RequestKind::SearchLibrary { library, .. }, .. }) = g.pending() else { panic!("{:?}", g.pending()) };
        assert_eq!(library.is_empty(), barred, "{about:?} {duration:?}");
    }
}

/// The ban is on the player, every one of them, and so holds where no spell or ability causes the search.
#[test]
fn a_resolved_ban_needs_no_causer() {
    let (mut g, _) = game(3, &[], &TUTOR);
    find(&mut g);
    assert!(g.state.stack.is_empty());
    let free = |g: &mut Game| {
        let cx = crate::Cx { g, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        assert_eq!(cx.effect_controller(), None);
        [A, B, C].map(|p| cantrip_api::Game::may_search(&cx, p, p))
    };
    assert_eq!(free(&mut g), [true; 3]);
    ban_searches(&mut g, Target::None, Duration::EndOfTurn);
    assert_eq!(free(&mut g), [false; 3]);
}

/// Of two players' controls the newer permanent's works (CR 613.7a, 724.1a), and of their exiles the card's owner chooses one (CR
/// 616.1): the player controlling them is asked (CR 724.5), and going back lets them choose the other.
#[test]
fn of_two_players_the_newest_controls_and_the_owner_chooses_the_exile() {
    let (mut g, put) = game(3, &[(&EXILER, C), (&CONTROLLER, C), (&CONTROLLER, B), (&EXILER, B)], &TUTOR);
    assert_eq!(g.state.player_controller(A), B);
    let (request, _, card) = asked(&g);
    let before = g.checkpoint();
    g.answer(request.id, A, Answer::Cards(vec![card])).unwrap();
    g.run();
    let choice = g.pending().cloned().expect("which exile");
    let RequestKind::ChooseReplacement { subject, ref sources, .. } = choice.kind else { panic!("{:?}", choice.kind) };
    assert_eq!((choice.player, subject, &sources[..]), (A, Some(card), &[put[0], put[3]][..]));
    assert_eq!(g.state.player_controller(A), B, "the search goes on until the cards found are dealt with");
    let here = g.checkpoint();
    g.goto(before);
    assert!(g.takeback.searching.is_empty(), "the run left is no part of the position gone to");
    for (index, player) in [(0, C), (1, B)] {
        g.goto(here);
        g.answer(choice.id, A, Answer::Index(index)).unwrap();
        g.run();
        let players: Vec<PlayerId> = g.state.permissions.iter().map(|p| p.player).collect();
        assert_eq!(players, [player]);
        assert!(!searching(&g));
    }
}

/// One player's two exiles do the same, so nothing is asked and one permission is given.
#[test]
fn two_exiles_of_one_player_ask_nothing() {
    let (mut g, _) = game(2, &[(&EXILER, B), (&EXILER, B)], &TUTOR);
    let found = find(&mut g);
    assert_eq!(g.state.obj(found).zone, Zone::exile(A));
    assert_eq!(g.state.permissions.len(), 1);
}

/// The controller of the newest control leaves the game while the search waits (CR 800.4a): the older one works on, and a
/// player who comes to control such a permanent as they leave controls the searcher (`searching::renew_control`).
#[test]
fn a_player_leaving_during_the_search_hands_the_control_on() {
    let (mut g, _) = game(3, &[(&CONTROLLER, C), (&CONTROLLER, B), (&EXILER, B)], &TUTOR);
    assert_eq!((g.state.player_controller(A), asked(&g).1), (B, SearchDestination::Exile));
    g.concede(B);
    g.run();
    assert_eq!((g.state.player_controller(A), asked(&g).1), (C, SearchDestination::Hand), "the exile left with B, and the question says so");
    let found = find(&mut g);
    assert_eq!(g.state.obj(found).zone, Zone::hand(A));
    assert!(!searching(&g) && g.state.player_controller(A) == A);
}

/// B, whose permanent controls A's search, is controlled by C (Mindslaver's effect): C decides for A, a decision of B's (CR 724.5), and
/// sees what A sees (CR 724.4); each effect's own controller is still who the permission is for.
#[test]
fn who_controls_the_controller_decides_the_search() {
    let (mut g, _) = game_with(3, &[(&CONTROLLER, B), (&EXILER, B)], &TUTOR, |g, put| {
        let now = g.state.timestamp();
        control(g, put[0], now, C, B);
    });
    assert_eq!((g.state.controlled_by(A), g.state.controlled_by(B)), (B, C));
    assert_eq!((g.state.player_controller(A), g.state.player_controller(B)), (C, C));
    assert!(g.state.sees_as(C, A) && g.state.sees_as(C, B) && g.state.sees_as(B, A) && !g.state.sees_as(A, B));
    find(&mut g);
    assert_eq!(g.state.permissions[0].player, B);
    assert_eq!(controls_of(&g), [(A, B), (A, A)]);
    assert_eq!((g.state.player_controller(A), g.state.player_controller(B)), (A, C), "B's control ends with the search, C's doesn't");
}

/// Of effects controlling one player the newest works, whatever made it (CR 724.1a, 613.10): one newer than the permanent's
/// keeps the control through the search, an older one gives way and is back after it.
#[test]
fn a_newer_control_of_the_searcher_stays() {
    for newer in [false, true] {
        let (mut g, _) = game_with(3, &[(&CARD_FOUND, A), (&CONTROLLER, B)], &TUTOR, |g, put| {
            let timestamp = if newer { g.state.timestamp() } else { g.state.obj(put[0]).timestamp };
            control(g, put[0], timestamp, C, A);
        });
        assert_eq!(g.state.player_controller(A), if newer { C } else { B });
        find(&mut g);
        assert_eq!(g.state.player_controller(A), C);
        let recorded: &[(PlayerId, PlayerId)] = if newer { &[] } else { &[(A, B), (A, C)] };
        assert_eq!(controls_of(&g), recorded);
    }
}
