//! The cards exiled to pay for a permanent spell with delve (CR 702.66a) are exiled with it, and with the permanent it becomes
//! (CR 607.2q), read with `Query::exiled_with`. A card that left exile is none of them, an object that left and came back is
//! another (CR 400.7), and a copy of the spell and its token read the original's (CR 707.10). Test-only cards.

use crate::{Cx, Game, Setup, ops};
use cantrip_api::*;

const YOU: PlayerId = PlayerId(0);
const THREE: ManaCost = ManaCost { generic: 3, ..ManaCost::ZERO };
const WITH_DELVE: PayWith = PayWith { delve: true, ..PayWith::NONE };

/// A {3} creature spell with delve.
static DRAKE: CardDef = CardDef {
    name: "Delve Link Test Drake",
    cost: THREE,
    has_cost: true,
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(3),
    pay_with: WITH_DELVE,
    ..CardDef::BLANK
};
/// A {3} sorcery with delve.
static STUDY: CardDef = CardDef { name: "Delve Link Test Study", cost: THREE, has_cost: true, types: TypeSet::of(&[CardType::Sorcery]), pay_with: WITH_DELVE, ..CardDef::BLANK };
/// A {3} creature spell with no delve of its own.
static BEAST: CardDef = CardDef { name: "Delve Link Test Beast", pay_with: PayWith::NONE, ..DRAKE };
/// "Spells you cast have delve."
static GIVER: CardDef = CardDef { name: "Delve Link Test Giver", types: TypeSet::of(&[CardType::Enchantment]), grants_pay_with: &[|_, _, _, _| WITH_DELVE], ..CardDef::BLANK };
static LAND: CardDef = CardDef { name: "Delve Link Test Land", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

fn cx(game: &mut Game) -> Cx<'_> {
    Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

fn put(game: &mut Game, def: &'static CardDef, zone: Zone) -> ObjectId {
    let id = game.state.push_obj(Obj::new(game.cards.id_of(def), YOU, zone));
    game.state.zone_push(zone, id);
    id
}

/// A game at your first main phase with `spell` in your hand, `there` on the battlefield and three cards in your graveyard.
fn game(spell: &'static CardDef, there: &[&'static CardDef]) -> (Game, ObjectId, [ObjectId; 3]) {
    let table = Box::leak(Box::new(CardTable::new([&DRAKE, &STUDY, &BEAST, &GIVER, &LAND])));
    let filler = table.id_of(&LAND);
    let mut game = Game::new(table, &Setup { decks: vec![vec![filler; 30], vec![filler; 30]], ..Default::default() });
    let spell = put(&mut game, spell, Zone::hand(YOU));
    for def in there {
        put(&mut game, def, Zone::BATTLEFIELD);
    }
    let buried = [(); 3].map(|()| put(&mut game, &LAND, Zone::graveyard(YOU)));
    for _ in 0..150 {
        game.run();
        let r = game.pending().cloned().expect("a question");
        if r.player == YOU && game.state.turn.active == YOU && game.state.turn.step() == Step::PrecombatMain && matches!(r.kind, RequestKind::Priority { .. }) {
            return (game, spell, buried);
        }
        let answer = match &r.kind {
            RequestKind::Priority { .. } => Answer::Pass,
            RequestKind::DeclareAttackers { .. } => Answer::Attack(Vec::new()),
            RequestKind::DeclareBlockers { .. } => Answer::Block(Vec::new()),
            RequestKind::DiscardToHandSize { count, hand } => Answer::Cards(hand.iter().copied().filter(|&c| c != spell).take(*count as usize).collect()),
            other => panic!("unexpected {other:?}"),
        };
        game.answer(r.id, r.player, answer).unwrap();
    }
    panic!("main phase never reached");
}

/// Answers the pending question with the first option `pick` accepts.
fn act(game: &mut Game, pick: impl Fn(&ActionOption) -> bool) {
    let r = game.pending().cloned().expect("a question");
    let options = match &r.kind {
        RequestKind::Priority { options } | RequestKind::PayCosts { options, .. } => options.clone(),
        other => panic!("unexpected {other:?}"),
    };
    let option = options.iter().find(|o| pick(o)).unwrap_or_else(|| panic!("not offered among {options:?}")).clone();
    game.answer(r.id, r.player, Answer::Act(Action::of(&option))).unwrap();
    game.run();
}

/// Casts `card` with every card of `buried` exiled for delve. Returns the spell and the cards as they are in exile.
fn cast(game: &mut Game, card: ObjectId, buried: &[ObjectId]) -> (ObjectId, Vec<ObjectId>) {
    act(game, |o| o.kind == ActionKind::CastSpell && o.source == Some(card));
    for &c in buried {
        if game.state.obj(c).zone.is(ZoneKind::Graveyard) && matches!(game.pending().map(|r| &r.kind), Some(RequestKind::PayCosts { .. })) {
            act(game, |o| o.kind == ActionKind::ExileToPay && o.index == PAY_DELVE && o.source == Some(c));
        }
    }
    let spell = game.state.stack.last().expect("the spell is on the stack").object;
    assert!(matches!(game.pending().map(|r| &r.kind), Some(RequestKind::Priority { .. })), "the spell is paid for");
    let exiled: Vec<ObjectId> = buried.iter().map(|&c| game.state.obj(c).became.expect("exiled for delve")).collect();
    assert!(exiled.iter().all(|&c| game.state.obj(c).zone.is(ZoneKind::Exile)));
    (spell, exiled)
}

/// Passes priority until the stack is empty, and what `spell` became.
fn resolve(game: &mut Game, spell: ObjectId) -> ObjectId {
    while !game.state.stack.is_empty() {
        let r = game.pending().cloned().expect("a question");
        assert!(matches!(r.kind, RequestKind::Priority { .. }), "unexpected {:?}", r.kind);
        game.answer(r.id, r.player, Answer::Pass).unwrap();
        game.run();
    }
    game.state.obj(spell).became.expect("the spell resolved")
}

/// What `object`'s delve exiled as it was cast, wherever it is now, asked with no read of the history counted.
fn exiled_to_cast(game: &mut Game, object: ObjectId) -> Vec<ObjectId> {
    let cx = cx(game);
    let by = cx.text_linked(object);
    cantrip_api::history::take_reads();
    let cards = cantrip_api::history::exiled_to_cast(&cx.g.state, by, &cx.g.log);
    assert_eq!(cantrip_api::history::take_reads(), 0, "what was paid is settled");
    cards
}

fn exiled_with(game: &mut Game, object: ObjectId) -> Vec<ObjectId> {
    let cx = cx(game);
    let by = cx.text_linked(object);
    cantrip_api::Query::exiled_with(&cx, by)
}

/// Puts a copy of `spell` on the stack.
fn copy_of(game: &mut Game, spell: ObjectId) -> ObjectId {
    ops::copy_spell(&mut cx(game), spell, YOU, false).ok().flatten().expect("the spell is copied")
}

/// Resolves `copy`, on top of the stack: the token it became.
fn token_of(game: &mut Game, copy: ObjectId) -> ObjectId {
    let at = game.state.stack.iter().position(|i| i.object == copy).expect("the copy is on the stack");
    let item = game.state.stack[at];
    ops::resolve_copy_as_token(&mut cx(game), &item, at).expect("the copy resolves");
    *game.state.battlefield().iter().rev().find(|&&id| game.state.obj(id).token).expect("the copy became a token")
}

/// CR 607.2q: the delved cards are exiled with the spell and with the permanent it becomes; one that leaves exile is not.
#[test]
fn the_delved_cards_are_exiled_with_the_permanent_while_they_stay_in_exile() {
    let (mut game, card, buried) = game(&DRAKE, &[]);
    let (spell, exiled) = cast(&mut game, card, &buried);
    assert_eq!(exiled_with(&mut game, spell), exiled);
    let drake = resolve(&mut game, spell);
    assert!(game.state.obj(drake).zone.is(ZoneKind::Battlefield));
    assert_eq!(exiled_with(&mut game, drake), exiled);
    cantrip_api::Game::return_to_hand(&mut cx(&mut game), &exiled[..1]);
    assert_eq!(exiled_with(&mut game, drake), exiled[1..]);
}

/// "Was exiled with" is about the past (Soulflayer; the owner's ruling, 2026-12-29): a delved card that has left exile was exiled with
/// the permanent all the same, and is read as it last was in exile (CR 608.2h). A copy of the spell and its token have it too (CR
/// 707.10), a permanent that left and came back has none (CR 400.7), and what was exiled with it otherwise is not what paid for it.
#[test]
fn a_delved_card_that_left_exile_was_exiled_with_the_permanent() {
    let (mut game, card, buried) = game(&DRAKE, &[]);
    let (spell, exiled) = cast(&mut game, card, &buried);
    let drake = resolve(&mut game, spell);
    let by = cx(&mut game).text_linked(drake);
    let other = put(&mut game, &LAND, Zone::graveyard(YOU));
    ops::exile_with(&mut cx(&mut game), &[other], by, false);
    cantrip_api::Game::return_to_hand(&mut cx(&mut game), &exiled[..1]);
    assert_eq!(exiled_to_cast(&mut game, drake), exiled);
    assert!(cantrip_api::Query::chars(&cx(&mut game), exiled[0]).is(CardType::Land));
    let gone = cantrip_api::Game::exile_all(&mut cx(&mut game), &[drake])[0];
    let back = put(&mut game, &DRAKE, Zone::BATTLEFIELD);
    assert_eq!(exiled_to_cast(&mut game, gone), []);
    assert_eq!(exiled_to_cast(&mut game, back), []);

    let (mut game, card, buried) = self::game(&DRAKE, &[]);
    let (spell, exiled) = cast(&mut game, card, &buried);
    let copy = copy_of(&mut game, spell);
    assert_eq!(exiled_to_cast(&mut game, copy), exiled);
    let token = token_of(&mut game, copy);
    cantrip_api::Game::return_to_hand(&mut cx(&mut game), &exiled[..1]);
    assert_eq!(exiled_to_cast(&mut game, token), exiled);
}

/// CR 400.7: the permanent exiled and put back is a new object, with nothing exiled with it.
#[test]
fn a_permanent_that_left_and_came_back_has_none() {
    let (mut game, card, buried) = game(&DRAKE, &[]);
    let (spell, exiled) = cast(&mut game, card, &buried);
    let drake = resolve(&mut game, spell);
    let gone = cantrip_api::Game::exile_all(&mut cx(&mut game), &[drake])[0];
    let back = put(&mut game, &DRAKE, Zone::BATTLEFIELD);
    assert_eq!(exiled_with(&mut game, gone), []);
    assert_eq!(exiled_with(&mut game, back), []);
    assert_eq!(exiled_with(&mut game, drake), exiled, "the one that left is still known by what it exiled");
}

/// CR 707.10: "If an effect of the copy refers to objects used to pay its costs, it uses the objects used to pay the costs of
/// the original spell": a copy, a copy of it, and the tokens they become. What the original exiled some other way is not theirs.
#[test]
fn a_copy_of_the_spell_and_its_token_read_the_originals() {
    let (mut game, card, buried) = game(&DRAKE, &[]);
    let (spell, exiled) = cast(&mut game, card, &buried);
    let other = put(&mut game, &LAND, Zone::graveyard(YOU));
    let by = cx(&mut game).text_linked(spell);
    let other = ops::exile_with(&mut cx(&mut game), &[other], by, false)[0];
    assert!(exiled_with(&mut game, spell).contains(&other));
    let copy = copy_of(&mut game, spell);
    let second = copy_of(&mut game, copy);
    assert_eq!(exiled_with(&mut game, copy), exiled);
    assert_eq!(exiled_with(&mut game, second), exiled, "a copy of a copy");
    let second_token = token_of(&mut game, second);
    let token = token_of(&mut game, copy);
    assert_ne!(second_token, token);
    assert_eq!(exiled_with(&mut game, token), exiled);
    assert_eq!(exiled_with(&mut game, second_token), exiled, "through a copy of a copy");
}

/// CR 607.2q: only a permanent spell's cost links, and only an ability printed on it: a sorcery's delved cards, and those exiled
/// for the delve another permanent gave, are exiled with nothing.
#[test]
fn a_sorcerys_delve_and_a_given_delve_link_nothing() {
    let (mut game, card, buried) = self::game(&STUDY, &[]);
    let (_, exiled) = cast(&mut game, card, &buried);
    assert!(exiled.iter().all(|&c| game.state.obj(c).exiled.is_none()));

    let (mut game, card, buried) = self::game(&BEAST, &[&GIVER]);
    let (spell, exiled) = cast(&mut game, card, &buried);
    assert!(exiled.iter().all(|&c| game.state.obj(c).exiled.is_none()));
    let beast = resolve(&mut game, spell);
    assert_eq!(exiled_with(&mut game, beast), []);

    let (mut game, card, buried) = self::game(&DRAKE, &[&GIVER]);
    let (spell, exiled) = cast(&mut game, card, &buried);
    let drake = resolve(&mut game, spell);
    assert_eq!(exiled_with(&mut game, drake), exiled, "its own delve paid");
}

/// Only a copy's cards are found by asking the history: a card and a token no spell became ask it nothing, so a loop of
/// Oblivion Rings (CR 104.4b) is still found, whose every round asks for the cards exiled with one (`history::note_read`).
#[test]
fn only_what_a_copied_spell_paid_is_a_read_of_the_history() {
    use cantrip_api::history::take_reads;
    let (mut game, card, buried) = game(&DRAKE, &[]);
    let (spell, exiled) = cast(&mut game, card, &buried);
    let mut made = Obj::new(game.cards.id_of(&BEAST), YOU, Zone::BATTLEFIELD);
    made.token = true;
    let made = game.state.push_obj(made);
    game.state.zone_push(Zone::BATTLEFIELD, made);
    let copy = copy_of(&mut game, spell);
    let token = token_of(&mut game, copy);
    take_reads();
    assert_eq!(exiled_with(&mut game, spell), exiled);
    assert_eq!(exiled_with(&mut game, made), []);
    assert_eq!(take_reads(), 0);
    assert_eq!(exiled_with(&mut game, token), exiled);
    assert!(take_reads() > 0);
    // The original has left the stack: the token still has what it paid.
    cantrip_api::Game::exile_all(&mut cx(&mut game), &[spell]);
    assert!(game.state.obj(spell).became.is_some() && game.state.stack.iter().all(|i| i.object != spell));
    assert_eq!(exiled_with(&mut game, token), exiled);

    let (mut game, card, buried) = self::game(&DRAKE, &[]);
    let (spell, exiled) = cast(&mut game, card, &buried);
    let drake = resolve(&mut game, spell);
    take_reads();
    assert_eq!(exiled_with(&mut game, drake), exiled);
    assert_eq!(take_reads(), 0);
}
