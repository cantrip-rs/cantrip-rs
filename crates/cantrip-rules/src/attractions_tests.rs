//! Attractions as the rules hold them (CR 718): the deck set apart from the library and dealt to the command zone (CR 718.2),
//! what opening and visiting do and record (CR 701.51, 701.52), and the card back that keeps an Attraction card out of a hand,
//! a library and a graveyard (CR 718.6) and a token that is a copy of one out of it. Over test cards.

use crate::{Cx, Frame, FrameKind, Game, Setup, ops};
use cantrip_api::*;

const A: PlayerId = PlayerId(0);
const B: PlayerId = PlayerId(1);

static BEAR: CardDef = CardDef { name: "Attraction Test Bear", types: TypeSet::of(&[CardType::Creature]), power: Some(2), toughness: Some(2), ..CardDef::BLANK };
/// 2 and 6 are lit up.
static STAND: CardDef = CardDef {
    name: "Attraction Test Stand",
    has_cost: false,
    types: TypeSet::of(&[CardType::Artifact]),
    subtypes: SubtypeSet::of(&[Subtype::Attraction]),
    attraction_lights: 0b10_0010,
    ..CardDef::BLANK
};
/// 3 and 6 are lit up.
static RIDE: CardDef = CardDef { name: "Attraction Test Ride", attraction_lights: 0b10_0100, ..STAND };

fn game(decks: [Vec<&'static CardDef>; 2], shuffle: bool) -> Game {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&BEAR, &STAND, &RIDE])));
    let decks = decks.map(|deck| deck.into_iter().map(|card| table.id_of(card)).collect()).to_vec();
    Game::new(table, &Setup { decks, shuffle, ..Default::default() })
}

fn cx(g: &mut Game) -> Cx<'_> {
    g.state.frame_push(Frame::new(FrameKind::Settle));
    let frame = g.state.agenda.len() - 1;
    Cx { g, frame, cursor: 0, mana_source: None, entering: None, damage: None, lineage: Vec::new(), asked_at: None, doer: None, producing: None, reached: None }
}

fn names(g: &Game, zone: Zone) -> Vec<&'static str> {
    g.state.zone(zone).iter().map(|&id| g.cards.get(g.state.obj(id).card).name).collect()
}

fn put(g: &mut Game, card: &'static CardDef, player: PlayerId, token: bool) -> ObjectId {
    let mut obj = Obj::new(g.cards.id_of(card), player, Zone::BATTLEFIELD);
    obj.token = token;
    let id = g.state.push_obj(obj);
    g.state.zone_push(Zone::BATTLEFIELD, id);
    id
}

#[test]
fn an_attraction_deck_is_apart_from_the_library() {
    let g = game([vec![&BEAR, &STAND, &BEAR, &RIDE], vec![&BEAR]], false);
    assert_eq!(names(&g, Zone::hand(A)), ["Attraction Test Bear"; 2], "the opening hand is dealt from what is left of the deck");
    assert!(g.state.zone(Zone::library(A)).is_empty());
    assert_eq!(names(&g, Zone::attraction_deck(A)), ["Attraction Test Stand", "Attraction Test Ride"]);
    assert_eq!(names(&g, Zone::attraction_deck(B)), Vec::<&str>::new());
    assert!(g.state.zone(Zone::COMMAND).is_empty(), "its cards are not among the command zone's face-up objects");
    let top = g.state.zone(Zone::attraction_deck(A))[0];
    assert!(crate::hidden_from(&g.state, A, top) && crate::hidden_from(&g.state, B, top), "nobody may look at it");
}

/// Shuffled with the game's own generator, whose first state is fixed: the order differs from the one listed, and no card is
/// lost.
#[test]
fn the_attraction_deck_is_shuffled_as_the_game_begins() {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&BEAR, &STAND, &RIDE])));
    let deck: Vec<CardId> = std::iter::repeat_n(table.id_of(&STAND), 8).chain(std::iter::repeat_n(table.id_of(&RIDE), 8)).collect();
    let g = Game::new(table, &Setup { decks: vec![deck, Vec::new()], shuffle: true, ..Default::default() });
    let dealt = names(&g, Zone::attraction_deck(A));
    assert_eq!(dealt.iter().filter(|n| **n == "Attraction Test Stand").count(), 8);
    let mut listed = dealt.clone();
    listed.sort_by_key(|n| *n != "Attraction Test Stand");
    assert_ne!(dealt, listed);
}

#[test]
fn opening_puts_the_top_card_onto_the_battlefield_and_an_empty_deck_opens_nothing() {
    let mut g = game([vec![&STAND, &RIDE], vec![]], false);
    let opened = cantrip_api::Game::open_attraction(&mut cx(&mut g), A).ok().flatten().expect("the top card");
    assert_eq!(names(&g, Zone::BATTLEFIELD), ["Attraction Test Stand"]);
    assert_eq!(g.state.obj(opened).controller, A);
    assert!(g.log.iter().any(|r| matches!(r.event, Event::ZoneChange { new, from, to, .. } if new == opened && from == Zone::attraction_deck(A) && to == Zone::BATTLEFIELD)));
    assert_eq!(cantrip_api::Game::open_attraction(&mut cx(&mut g), B).ok(), Some(None), "a player without an Attraction deck opens nothing");
    assert_eq!(names(&g, Zone::BATTLEFIELD), ["Attraction Test Stand"]);
}

/// The events of a roll to visit by `A` that shows `face`, over a Stand and a Ride of theirs and a Stand of `B`'s.
fn visit(face: u8) -> Vec<Event> {
    let mut g = game([vec![], vec![]], false);
    put(&mut g, &STAND, A, false);
    put(&mut g, &RIDE, A, false);
    put(&mut g, &STAND, B, false);
    g.state.force_rolls(&[face]);
    let from = g.log.len();
    cantrip_api::Game::roll_to_visit_attractions(&mut cx(&mut g), A);
    g.log.iter().skip(from).map(|r| r.event).collect()
}

#[test]
fn each_attraction_with_the_number_lit_up_is_visited() {
    for (face, visited) in [(1, 0), (2, 1), (3, 1), (4, 0), (5, 0), (6, 2)] {
        let events = visit(face);
        assert_eq!(events[0], Event::DieRolled { player: A, sides: 6, natural: face, result: face as i32 });
        assert_eq!(events[1], Event::RolledToVisit { player: A, result: face as i32 });
        assert_eq!(events.len(), 2 + visited, "{face}");
        assert!(events[2..].iter().all(|e| matches!(e, Event::AttractionVisited { player: A, .. })), "never the opponent's");
    }
    let of = |face: u8| visit(face).into_iter().find_map(|e| if let Event::AttractionVisited { permanent, .. } = e { Some(permanent) } else { None });
    assert_ne!(of(2), of(3), "2 is the Stand's and 3 the Ride's");
}

#[test]
fn an_attraction_card_goes_to_the_junkyard_from_anywhere_to_a_hand_library_or_graveyard() {
    for to in [Zone::hand(A), Zone::library(A), Zone::graveyard(A)] {
        let mut g = game([vec![], vec![]], false);
        let stand = put(&mut g, &STAND, A, false);
        ops::move_to_for(&mut cx(&mut g), stand, to, ZoneReason::Other);
        assert!(g.state.zone(to).is_empty(), "{to:?}");
        assert_eq!(names(&g, Zone::COMMAND), ["Attraction Test Stand"]);
    }
    // Exile is no such zone, nor is a card without the card back sent there.
    let mut g = game([vec![], vec![]], false);
    let (stand, bear) = (put(&mut g, &STAND, A, false), put(&mut g, &BEAR, A, false));
    ops::move_to_for(&mut cx(&mut g), stand, Zone::exile(A), ZoneReason::Exile);
    ops::move_to_for(&mut cx(&mut g), bear, Zone::graveyard(A), ZoneReason::Destroy);
    assert_eq!((names(&g, Zone::exile(A)), names(&g, Zone::graveyard(A))), (vec!["Attraction Test Stand"], vec!["Attraction Test Bear"]));
    assert!(g.state.zone(Zone::COMMAND).is_empty());
}

/// A token that is a copy of an Attraction is no card with that back: it dies as a token does. The card itself, a copy of
/// something else as it leaves, is one still.
#[test]
fn the_card_back_is_the_cards_and_not_a_copys() {
    let mut g = game([vec![], vec![]], false);
    let token = put(&mut g, &STAND, A, true);
    let copy = put(&mut g, &STAND, A, false);
    let bear = g.cards.id_of(&BEAR);
    g.state.update_obj(copy, |o| o.copy = Some(Copiable::of(bear)));
    for id in [token, copy] {
        ops::move_to_for(&mut cx(&mut g), id, Zone::graveyard(A), ZoneReason::Destroy);
    }
    assert_eq!(names(&g, Zone::COMMAND), ["Attraction Test Stand"]);
    let moves: Vec<Zone> = g.log.iter().filter_map(|r| if let Event::ZoneChange { to, .. } = r.event { Some(to) } else { None }).collect();
    assert_eq!(moves, [Zone::graveyard(A), Zone::COMMAND]);
}

/// A permanent phased out until a 3 or less is rolled to visit phases in immediately after the first such roll of that player, with
/// its effects and no untap step before it (CR 610.4, 610.4a); another player's low roll and a 4 leave it out.
#[test]
fn a_permanent_phased_out_until_a_low_visit_roll_returns_with_that_roll_only() {
    let mut g = game([vec![], vec![]], false);
    let (bear, wheel) = (put(&mut g, &BEAR, B, false), put(&mut g, &RIDE, A, false));
    let item = crate::actions::stack_item(StackKind::Triggered, wheel, AbilityRef { card: g.cards.id_of(&RIDE), index: 0 }, A, &[]);
    g.state.force_rolls(&[4, 1, 3]);
    cantrip_api::Game::phase_out_until_visit_roll(&mut cx(&mut g), bear, &item);
    let out = |g: &Game| g.state.zone(Zone::PHASED_OUT) == [bear];
    assert!(out(&g));
    crate::phasing::untap_step(&mut cx(&mut g), B);
    assert!(out(&g), "in no untap step");
    for player in [A, B] {
        cantrip_api::Game::roll_to_visit_attractions(&mut cx(&mut g), player);
        assert!(out(&g), "a 4 of theirs, a 1 of another player's");
    }
    cantrip_api::Game::roll_to_visit_attractions(&mut cx(&mut g), A);
    assert!(!out(&g) && g.state.battlefield().contains(&bear));
}

/// CR 610.4c: the roll it would wait for came after the visit and before the ability resolves, so the permanent doesn't phase out.
#[test]
fn a_low_visit_roll_before_the_ability_resolves_keeps_the_permanent_in() {
    for (last, stays) in [(3, true), (4, false)] {
        let mut g = game([vec![], vec![]], false);
        let (bear, wheel) = (put(&mut g, &BEAR, B, false), put(&mut g, &STAND, A, false));
        let item = crate::actions::stack_item(StackKind::Triggered, wheel, AbilityRef { card: g.cards.id_of(&STAND), index: 0 }, A, &[]);
        g.state.force_rolls(&[1, 6, last]);
        for _ in 0..3 {
            cantrip_api::Game::roll_to_visit_attractions(&mut cx(&mut g), A);
        }
        cantrip_api::Game::phase_out_until_visit_roll(&mut cx(&mut g), bear, &item);
        assert_eq!(g.state.battlefield().contains(&bear), stays, "{last}");
    }
}

/// "Until end of turn, or until any player rolls a 1, whichever comes first" (CR 611.2a).
#[test]
fn an_effect_until_a_one_is_rolled_ends_with_it_or_with_the_turn() {
    let flying = |g: &mut Game, bear| cx(g).chars(bear).has(Keyword::Flying);
    let begin = || {
        let mut g = game([vec![], vec![]], false);
        let bear = put(&mut g, &BEAR, A, false);
        cantrip_api::Game::add_effect(&mut cx(&mut g), bear, bear, EffectKind::AddKeywords(Keywords::of(&[Keyword::Flying])), Duration::EndOfTurnOrRolled(1));
        assert!(flying(&mut g, bear));
        (g, bear)
    };
    let (mut g, bear) = begin();
    g.state.force_rolls(&[2, 1]);
    cantrip_api::Game::roll_die(&mut cx(&mut g), B, 20);
    assert!(flying(&mut g, bear), "a 2");
    cantrip_api::Game::roll_die(&mut cx(&mut g), B, 20);
    assert!(!flying(&mut g, bear), "a 1 of any player on any die");
    let (mut g, bear) = begin();
    crate::turn::cleanup(&mut cx(&mut g)).ok().expect("no question");
    assert!(!flying(&mut g, bear));
}

fn yours(_: &dyn cantrip_api::Game, me: &Asker, player: PlayerId) -> bool {
    player == me.controller
}

/// Pays nothing, for the dice that show less than 4.
fn low(_: &mut dyn cantrip_api::Game, _: &Asker, naturals: &[u32]) -> Result<Vec<usize>, Suspend> {
    Ok((0..naturals.len()).filter(|&i| naturals[i] < 4).collect())
}

static REROLLER: CardDef = CardDef {
    name: "Attraction Test Reroller",
    types: TypeSet::of(&[CardType::Artifact]),
    rerolls: &[RerollRule { applies: yours, pay: low }],
    ..CardDef::BLANK
};

/// A die rolled again was never rolled (CR 706.2b): each ability gives one reroll a turn, used up by paying and not by keeping the
/// die, and none of an opponent's die.
#[test]
fn a_die_is_rerolled_once_each_turn_by_each_ability_and_only_the_last_roll_is_recorded() {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&REROLLER])));
    let rolls = |rerollers: usize, player: PlayerId, faces: &[u8], times: usize| -> Vec<u8> {
        let mut g = Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
        for _ in 0..rerollers {
            put(&mut g, &REROLLER, A, false);
        }
        g.state.see_statics();
        g.state.force_rolls(faces);
        for _ in 0..times {
            cantrip_api::Game::roll_die(&mut cx(&mut g), player, 6);
        }
        g.log.iter().filter_map(|r| if let Event::DieRolled { natural, .. } = r.event { Some(natural) } else { None }).collect()
    };
    assert_eq!(rolls(1, A, &[5, 1, 2, 3], 3), [5, 2, 3], "5 is kept, 1 rolled again, 3 no more");
    assert_eq!(rolls(2, A, &[1, 2, 3], 1), [3], "each of two once");
    assert_eq!(rolls(1, B, &[1], 1), [1]);
}

/// "One or more dice you rolled": one use rolls any of the dice rolled together again (the ruling of 2022-10-07), as one roll.
#[test]
fn one_reroll_is_of_any_of_the_dice_rolled_together() {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&REROLLER])));
    let mut g = Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
    put(&mut g, &REROLLER, A, false);
    g.state.see_statics();
    g.state.force_rolls(&[1, 5, 3, 2, 6]);
    let rolls = cantrip_api::Game::roll_dice(&mut cx(&mut g), A, 6, 3);
    assert_eq!(rolls.iter().map(|r| r.natural).collect::<Vec<_>>(), [2, 5, 6]);
    assert_eq!(g.log.iter().filter(|r| matches!(r.event, Event::DieRolled { .. })).count(), 3);
}

static ROLLED_A_FOUR: CardDef = CardDef {
    name: "Attraction Test Clerk",
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[triggered(when_asked(EventMask::DIE_ROLLED, cantrip_mechanics::triggers::you_roll_a::<4>), |_, _| Ok(()), "Whenever you roll a 4, do nothing.")],
    ..CardDef::BLANK
};

/// "Whenever you roll a 4" asks the result, after modifiers (CR 706.2), and not the natural face.
#[test]
fn whenever_you_roll_a_four_reads_the_modified_result() {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&ROLLED_A_FOUR])));
    for (face, modifier, triggers) in [(4, 0, 1), (3, 1, 1), (4, 1, 0)] {
        let mut g = Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
        put(&mut g, &ROLLED_A_FOUR, A, false);
        g.state.force_rolls(&[face]);
        cantrip_api::Game::roll_die_modified(&mut cx(&mut g), A, 6, modifier);
        assert_eq!(g.state.triggers.len(), triggers, "{face} + {modifier}");
    }
}
