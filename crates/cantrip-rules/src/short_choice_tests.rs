//! A choice of exactly so many cards, made as an effect resolves, with fewer that its rule lets be chosen: as many as can be are
//! chosen (CR 101.3, 609.3), and the question always has an answer (`Cx::as_allowed`). Over test cards.

use crate::{Cx, Game, Setup};
use cantrip_api::select::answers;
use cantrip_api::*;
use cantrip_mechanics::{choose, select};

const fn creature(name: &'static str) -> CardDef {
    CardDef { name, types: TypeSet::of(&[CardType::Creature]), power: Some(2), toughness: Some(2), ..CardDef::BLANK }
}

static BEAR: CardDef = creature("Short Choice Test Bear");
static WOLF: CardDef = creature("Short Choice Test Wolf");
static RELIC: CardDef = CardDef { name: "Short Choice Test Relic", types: TypeSet::of(&[CardType::Artifact]), ..CardDef::BLANK };

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

fn cx(game: &mut Game) -> Cx<'_> {
    Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

fn game() -> (Game, &'static CardTable) {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&BEAR, &WOLF, &RELIC])));
    (Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() }), table)
}

fn put(game: &mut Game, table: &CardTable, def: &'static CardDef, zone: Zone, owner: PlayerId) -> ObjectId {
    let id = game.state.push_obj(Obj::new(table.id_of(def), owner, zone));
    let timestamp = game.state.timestamp();
    game.state.update_obj(id, |o| o.timestamp = timestamp);
    game.state.zone_push(zone, id);
    game.state.see_statics();
    id
}

/// The rule of the question `YOU` are asked, or the answer given unasked.
fn asked(cx: &Cx<'_>, source: ObjectId, purpose: Purpose, cards: &[ObjectId], rule: Selection) -> Result<Selection, Answer> {
    match cx.as_allowed(YOU, choose::select_question(source, purpose, cards.to_vec(), rule))? {
        RequestKind::ChooseCards { rule, .. } => Ok(*rule),
        other => panic!("expected a choice of cards, got {other:?}"),
    }
}

/// Whether `selected` answers the question.
fn takes(cx: &Cx<'_>, source: ObjectId, cards: &[ObjectId], rule: &Selection, selected: &[ObjectId]) -> bool {
    answers(cx, rule, YOU, source, cards, selected)
}

/// "Choose two creatures", of one creature and an artifact: the one is chosen, neither none nor the artifact with it.
#[test]
fn two_of_a_quality_with_one_that_has_it_takes_the_one() {
    let (mut game, table) = game();
    let relic = put(&mut game, table, &RELIC, Zone::BATTLEFIELD, YOU);
    let bear = put(&mut game, table, &BEAR, Zone::BATTLEFIELD, YOU);
    let cx = cx(&mut game);
    let cards = [relic, bear];
    let rule = asked(&cx, relic, Purpose::Choose, &cards, select::creature_permanents(select::exactly(2))).expect("asked");
    assert_eq!(rule.count, Count::AsManyAsCan(2));
    assert!(takes(&cx, relic, &cards, &rule, &[bear]));
    assert!(!takes(&cx, relic, &cards, &rule, &[]));
    assert!(!takes(&cx, relic, &cards, &rule, &[bear, relic]));
}

/// "Choose two cards with different names" of two Bears takes one; of a Bear and a Wolf it is still exactly two.
#[test]
fn two_with_different_names_of_two_with_one_name_takes_one() {
    let (mut game, table) = game();
    let relic = put(&mut game, table, &RELIC, Zone::BATTLEFIELD, YOU);
    let [bear, twin, wolf] = [&BEAR, &BEAR, &WOLF].map(|def| put(&mut game, table, def, Zone::graveyard(YOU), YOU));
    let cx = cx(&mut game);
    let rule = || Selection::new(select::exactly(2)).with(select::DIFFERENT_NAMES);
    let short = asked(&cx, relic, Purpose::Choose, &[bear, twin], rule()).expect("asked");
    assert_eq!(short.count, Count::AsManyAsCan(2));
    assert!(takes(&cx, relic, &[bear, twin], &short, &[twin]));
    assert!(!takes(&cx, relic, &[bear, twin], &short, &[bear, twin]));
    let whole = asked(&cx, relic, Purpose::Choose, &[bear, twin, wolf], rule()).expect("asked");
    assert_eq!(whole.count, Count::Exactly(2));
    assert!(!takes(&cx, relic, &[bear, twin, wolf], &whole, &[wolf]));
}

/// "Sacrifice two creatures", asked over every permanent, by a player with one creature and a relic: the creature (CR 701.21a),
/// whoever controls another. With no creature of their own, nothing is asked.
#[test]
fn a_sacrifice_of_two_creatures_with_one_to_sacrifice_takes_the_one() {
    let (mut game, table) = game();
    let relic = put(&mut game, table, &RELIC, Zone::BATTLEFIELD, YOU);
    let bear = put(&mut game, table, &BEAR, Zone::BATTLEFIELD, YOU);
    let theirs = put(&mut game, table, &WOLF, Zone::BATTLEFIELD, THEM);
    let cx = cx(&mut game);
    let creatures = || select::creature_permanents(select::exactly(2));
    for cards in [&[relic, bear][..], &[relic, bear, theirs]] {
        let rule = asked(&cx, relic, Purpose::Sacrifice, cards, creatures()).expect("asked");
        assert_eq!(rule.count, Count::AsManyAsCan(2));
        assert!(takes(&cx, relic, cards, &rule, &[bear]));
        assert!(!takes(&cx, relic, cards, &rule, &[]));
    }
    assert_eq!(asked(&cx, relic, Purpose::Sacrifice, &[relic, theirs], creatures()).err(), Some(Answer::Cards(Vec::new())));
}

/// None of a hand fits "discard a creature card": the player is asked all the same, for the other players would learn from a
/// question left out that the hand holds no creature card (CR 400.2), and none is the answer. With a creature card, that card.
#[test]
fn a_discard_with_a_quality_no_card_in_hand_has_is_asked_and_takes_none() {
    let (mut game, table) = game();
    let source = put(&mut game, table, &RELIC, Zone::BATTLEFIELD, YOU);
    let relic = put(&mut game, table, &RELIC, Zone::hand(YOU), YOU);
    let bear = put(&mut game, table, &BEAR, Zone::hand(YOU), YOU);
    let cx = cx(&mut game);
    let creature_card = || select::cards(select::exactly(1)).with(select::CREATURE);
    let rule = asked(&cx, source, Purpose::Discard, &[relic], creature_card()).expect("asked");
    assert!(takes(&cx, source, &[relic], &rule, &[]));
    assert!(!takes(&cx, source, &[relic], &rule, &[relic]));
    let rule = asked(&cx, source, Purpose::Discard, &[relic, bear], creature_card()).expect("asked");
    assert_eq!(rule.count, Count::Exactly(1));
    assert!(!takes(&cx, source, &[relic, bear], &rule, &[]));
}

/// None of the permanents fits: every player sees that, and nothing is asked. A choice that pays a cost is left whole (CR 118.3).
#[test]
fn a_choice_no_permanent_fits_is_not_asked_and_a_cost_is_not_cut_short() {
    let (mut game, table) = game();
    let relic = put(&mut game, table, &RELIC, Zone::BATTLEFIELD, YOU);
    let cx = cx(&mut game);
    let creature = || select::creature_permanents(select::exactly(1));
    assert_eq!(asked(&cx, relic, Purpose::ReturnToHand, &[relic], creature()).err(), Some(Answer::Cards(Vec::new())));
    let cost = Selection { pays: Some("Return a creature".to_string()), ..creature() };
    assert_eq!(asked(&cx, relic, Purpose::ReturnToHand, &[relic], cost).expect("asked").count, Count::Exactly(1));
}
