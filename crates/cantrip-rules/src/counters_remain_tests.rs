//! "Counters remain on this card as it moves to any zone other than a player's hand or library" (`CardDef::counters_remain`,
//! Skullbriar, the Walking Grave and Me, the Immortal), the exception to CR 122.2, over test cards: which moves they remain
//! through, that they are not put on it anew, and that the ability is judged where the object is before it moves.

use crate::{Cx, Game, Setup, counters, ops};
use cantrip_api::*;

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

/// A 1/1 its counters remain on.
static GRAVE: CardDef = CardDef {
    name: "Remaining Test Grave",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    counters_remain: true,
    ..CardDef::BLANK
};

static BEAR: CardDef =
    CardDef { name: "Remaining Test Bear", types: TypeSet::of(&[CardType::Creature]), power: Some(2), toughness: Some(2), ..CardDef::BLANK };

fn in_a_graveyard(view: &dyn LayerQuery, _: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    view.state().obj(affected).zone.is(ZoneKind::Graveyard)
}

/// Yixlid Jailer's ability.
static JAILER: CardDef = CardDef {
    name: "Remaining Test Jailer",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(1),
    statics: &[loses_all_abilities(in_a_graveyard, "Cards in graveyards lose all abilities.").everywhere()],
    ..CardDef::BLANK
};

fn on_a_permanent(_: &dyn Query, _: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Counters(_))
}

fn twice(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::Counters(c) = proposal {
        for n in &mut c.counts {
            *n *= 2;
        }
    }
}

/// Doubling Season's second ability.
static DOUBLER: CardDef = CardDef {
    name: "Remaining Test Doubler",
    types: TypeSet::of(&[CardType::Enchantment]),
    replacements: &[replacement(ReplacementKind::Counters, on_a_permanent, twice, "twice that many counters")],
    ..CardDef::BLANK
};

fn game() -> Game {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&GRAVE, &BEAR, &JAILER, &DOUBLER])));
    let mut game = Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
    game.verify = true;
    game
}

fn cx(game: &mut Game) -> Cx<'_> {
    Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

fn put(cx: &mut Cx, def: &'static CardDef, zone: Zone) -> ObjectId {
    let card = cx.g.cards.id_of(def);
    let id = cx.st().push_obj(Obj::new(card, YOU, zone));
    cx.st().zone_push(zone, id);
    cx.st().see_statics();
    id
}

/// `def` on the battlefield with two +1/+1 counters, a flying counter and a charge counter.
fn grown(cx: &mut Cx, def: &'static CardDef) -> ObjectId {
    let id = put(cx, def, Zone::BATTLEFIELD);
    for (kind, n) in COUNTERS {
        counters::put(cx, id, kind, n, YOU, counters::How::Effect);
    }
    id
}

const COUNTERS: [(CounterKind, i32); 3] = [(CounterKind::PlusOne, 2), (CounterKind::Flying, 1), (CounterKind::Charge, 1)];

fn on(cx: &Cx, id: ObjectId) -> Vec<(CounterKind, i32)> {
    let mut all: Vec<_> = cx.s().obj(id).counter_kinds().collect();
    all.sort_by_key(|&(kind, _)| COUNTERS.iter().position(|c| c.0 == kind));
    all
}

fn onto_battlefield(cx: &mut Cx, id: ObjectId, with: &[(CounterKind, i32)]) -> ObjectId {
    ops::put_onto_battlefield_with(cx, &[(id, YOU, false)], ZoneReason::Other, with).expect("nothing is asked")[0]
}

/// Every kind stays on it through each zone but a hand and a library, where they cease to exist (CR 122.2), and its power
/// counts its +1/+1 counters in each (CR 122.1a). Another creature's never remain.
#[test]
fn they_remain_in_every_zone_but_a_hand_and_a_library() {
    let mut game = game();
    let mut cx = cx(&mut game);
    let mut grave = grown(&mut cx, &GRAVE);
    for to in [Zone::graveyard(YOU), Zone::exile(YOU), Zone::COMMAND, Zone::STACK, Zone::graveyard(YOU)] {
        grave = ops::move_to(&mut cx, grave, to);
        assert_eq!(on(&cx, grave), COUNTERS, "in {to:?}");
        assert_eq!(cx.chars(grave).power, Some(3), "in {to:?}");
        assert!(cx.chars(grave).keywords.has(Keyword::Flying), "in {to:?}");
    }
    grave = onto_battlefield(&mut cx, grave, &[]);
    assert_eq!(on(&cx, grave), COUNTERS);
    for to in [Zone::hand(YOU), Zone::library(YOU)] {
        let grave = grown(&mut cx, &GRAVE);
        let moved = ops::move_to(&mut cx, grave, to);
        assert_eq!(on(&cx, moved), [], "in {to:?}");
        let back = onto_battlefield(&mut cx, moved, &[]);
        assert_eq!(on(&cx, back), []);
    }
    let bear = grown(&mut cx, &BEAR);
    let moved = ops::move_to(&mut cx, bear, Zone::graveyard(YOU));
    assert_eq!(on(&cx, moved), []);
}

/// They are not put on it: nothing doubles them and nothing is told of them. Those it enters with besides are (CR 122.6), and
/// the total told counts the ones that remained.
#[test]
fn they_are_not_put_on_it_again() {
    let mut game = game();
    let mut cx = cx(&mut game);
    let grave = grown(&mut cx, &GRAVE);
    let grave = ops::move_to(&mut cx, grave, Zone::graveyard(YOU));
    put(&mut cx, &DOUBLER, Zone::BATTLEFIELD);
    let from = cx.g.log.len();
    let entered = onto_battlefield(&mut cx, grave, &[(CounterKind::PlusOne, 1)]);
    let told: Vec<_> = cx.g.log[from..]
        .iter()
        .filter_map(|r| match r.event {
            Event::CountersPut { object, kind, amount, total, .. } => Some((object, kind, amount, total)),
            _ => None,
        })
        .collect();
    assert_eq!(told, [(entered, CounterKind::PlusOne, 2, 4)]);
    assert_eq!(on(&cx, entered), [(CounterKind::PlusOne, 4), (CounterKind::Flying, 1), (CounterKind::Charge, 1)]);
}

/// The ability is asked of the object where it is (Skullbriar's rulings): a card that has lost its abilities in a graveyard
/// loses its counters as it leaves, and one that has them on the battlefield keeps its counters as it dies under the same Jailer.
#[test]
fn it_needs_the_ability_where_it_moves_from() {
    let mut game = game();
    let mut cx = cx(&mut game);
    put(&mut cx, &JAILER, Zone::BATTLEFIELD);
    let grave = grown(&mut cx, &GRAVE);
    let dead = ops::move_to(&mut cx, grave, Zone::graveyard(YOU));
    assert_eq!(on(&cx, dead), COUNTERS);
    let entered = onto_battlefield(&mut cx, dead, &[]);
    assert_eq!(on(&cx, entered), []);

    let grave = grown(&mut cx, &GRAVE);
    cantrip_api::Game::add_effect(&mut cx, grave, grave, EffectKind::LoseAllAbilities, Duration::EndOfTurn);
    let dead = ops::move_to(&mut cx, grave, Zone::graveyard(YOU));
    assert_eq!(on(&cx, dead), []);
}

/// The Jailer leaving in the same move is there as the move is decided.
#[test]
fn it_is_decided_before_anything_moves() {
    let mut game = game();
    let mut cx = cx(&mut game);
    let grave = grown(&mut cx, &GRAVE);
    let grave = ops::move_to(&mut cx, grave, Zone::graveyard(YOU));
    let jailer = put(&mut cx, &JAILER, Zone::BATTLEFIELD);
    let moves = [ops::Moving::to(jailer, Zone::exile(YOU)), ops::Moving::to(grave, Zone::exile(YOU))];
    let moved = ops::move_together(&mut cx, &moves, ZoneReason::Exile);
    assert_eq!(on(&cx, moved[1]), []);
}

/// A permanent that is a copy of it has the ability, and what it becomes, no longer a copy, does not.
#[test]
fn a_copy_keeps_them_as_it_leaves_and_no_further() {
    let mut game = game();
    let mut cx = cx(&mut game);
    let clone = grown(&mut cx, &BEAR);
    let values = Copiable::of(cx.g.cards.id_of(&GRAVE));
    cx.st().update_obj(clone, |o| o.copy = Some(values));
    let dead = ops::move_to(&mut cx, clone, Zone::graveyard(YOU));
    assert_eq!(on(&cx, dead), COUNTERS);
    let gone = ops::move_to(&mut cx, dead, Zone::exile(YOU));
    assert_eq!(on(&cx, gone), []);
}

/// A keyword counter that remains has the timestamp it was put on with (CR 613.7c), so a later loss of all abilities still takes
/// what it gives once the permanent has moved and come back; one more of the kind put on it as it enters gives them all a new one.
#[test]
fn a_remaining_keyword_counter_keeps_its_timestamp() {
    let mut game = game();
    let mut cx = cx(&mut game);
    let grave = grown(&mut cx, &GRAVE);
    let stamp = cx.s().counter_stamp(grave, CounterKind::Flying);
    let dead = ops::move_to(&mut cx, grave, Zone::graveyard(YOU));
    assert_eq!(cx.s().counter_stamp(dead, CounterKind::Flying), stamp);
    let mark = cx.s().mark();
    let entered = onto_battlefield(&mut cx, dead, &[]);
    assert_eq!(cx.s().counter_stamp(entered, CounterKind::Flying), stamp);
    assert!(cx.s().obj(entered).timestamp > stamp);
    cx.st().rollback(mark);
    assert_eq!(on(&cx, dead), COUNTERS);
    let entered = onto_battlefield(&mut cx, dead, &[(CounterKind::Flying, 1)]);
    assert_eq!(cx.s().counter_stamp(entered, CounterKind::Flying), cx.s().obj(entered).timestamp);
}

/// It is judged as it would exist on the battlefield with them (CR 614.12), under whoever's control it enters.
#[test]
fn it_is_judged_beforehand_with_them() {
    let mut game = game();
    let mut cx = cx(&mut game);
    let grave = grown(&mut cx, &GRAVE);
    let grave = ops::move_to(&mut cx, grave, Zone::graveyard(YOU));
    let would = ops::as_it_would_exist(&mut cx, &Entering::new(grave, THEM));
    assert_eq!((would.chars.power, would.chars.toughness), (Some(3), Some(3)));
    assert_eq!(on(&cx, grave), COUNTERS, "the question changes nothing");
}

/// A permanent merged with it (CR 731.3): the counters on that permanent are on each card it becomes, whichever component has the
/// ability, where those of one without it are on none.
#[test]
fn a_merged_permanent_leaves_them_on_each_of_its_cards() {
    for (under, remain) in [(&GRAVE, true), (&JAILER, false)] {
        let mut game = game();
        let mut cx = cx(&mut game);
        let host = grown(&mut cx, &BEAR);
        let card = cx.g.cards.id_of(under);
        let part = cantrip_state::MergedPart {
            card,
            face: card,
            token: false,
            commander_id: None,
            copy: None,
            on_top: false,
            timestamp: cx.st().timestamp(),
            prior: None,
            melded: false,
            face_down: false,
        };
        let own_face = cx.g.cards.id_of(&BEAR);
        let merge = cantrip_state::Merge { own_face, own_token: false, own_commander_id: None, own_face_down: None, parts: vec![part] };
        cx.st().set_merge(host, merge);
        let top = ops::move_to(&mut cx, host, Zone::graveyard(YOU));
        let cards = cx.s().zone(Zone::graveyard(YOU)).to_vec();
        assert_eq!((cards.len(), cards.contains(&top)), (2, true));
        for card in cards {
            assert_eq!(on(&cx, card), if remain { COUNTERS.to_vec() } else { Vec::new() });
        }
    }
}

/// A card judged as the spell it would be is judged with the counters that would remain on it, and without them where it has lost
/// the ability (CR 122.2, 601.2a). Those on another card are never on its spell.
#[test]
fn the_spell_it_would_be_is_judged_with_them() {
    for (def, jailed, power) in [(&GRAVE, false, 3), (&GRAVE, true, 1), (&BEAR, false, 2)] {
        let mut game = game();
        let mut cx = cx(&mut game);
        let card = put(&mut cx, def, Zone::graveyard(YOU));
        for (kind, n) in COUNTERS {
            counters::put(&mut cx, card, kind, n, YOU, counters::How::Effect);
        }
        if jailed {
            put(&mut cx, &JAILER, Zone::BATTLEFIELD);
        }
        let face = cx.g.cards.id_of(def);
        let judged = crate::layers::chars_as_face(cx.cards(), cx.s(), &cx.g.log, card, face);
        assert_eq!((judged.power, judged.keywords.has(Keyword::Flying)), (Some(power), power == 3), "{}", def.name);
        if def.counters_remain {
            let spell = ops::as_cast(&mut cx, card, None, None, YOU, |cx| cx.chars(card));
            assert_eq!((spell.power, spell.keywords.has(Keyword::Flying)), (Some(power), power == 3), "{}", def.name);
        }
        assert_eq!(on(&cx, card), COUNTERS, "the question changes nothing");
    }
}

/// A card exiled face down has no abilities (CR 406.3a), so one that leaves exile so loses its counters. It is turned face up
/// before it is cast, and is judged as the spell it would be with them.
#[test]
fn a_card_exiled_face_down_loses_them_unless_it_is_cast() {
    let mut game = game();
    let mut cx = cx(&mut game);
    let grave = grown(&mut cx, &GRAVE);
    let hidden = ops::move_to(&mut cx, grave, Zone::exile(YOU));
    cx.st().update_obj(hidden, |o| o.face_down = true);
    let spell = ops::as_cast(&mut cx, hidden, None, None, YOU, |cx| cx.chars(hidden));
    assert_eq!((spell.power, spell.keywords.has(Keyword::Flying)), (Some(3), true));
    let gone = ops::move_to(&mut cx, hidden, Zone::graveyard(YOU));
    assert_eq!(on(&cx, gone), []);
}

/// Every counter that gives an ability gives it wherever its card is: one named for a keyword (trample over planeswalkers among
/// them) and one that is hexproof from a quality (CR 122.1b), on the battlefield and as it remains in a graveyard and in exile.
#[test]
fn every_kind_of_keyword_counter_gives_its_ability_where_it_remains() {
    let mut game = game();
    let mut cx = cx(&mut game);
    for &kind in CounterKind::ALL.iter().filter(|k| k.keyword().is_some() || k.hexproof_from().is_some()) {
        let mut grave = put(&mut cx, &GRAVE, Zone::BATTLEFIELD);
        counters::put(&mut cx, grave, kind, 1, YOU, counters::How::Effect);
        for to in [None, Some(Zone::graveyard(YOU)), Some(Zone::exile(YOU))] {
            if let Some(to) = to {
                grave = ops::move_to(&mut cx, grave, to);
            }
            let chars = cx.chars(grave);
            if let Some(keyword) = kind.keyword() {
                assert!(chars.keywords.has(keyword), "{kind:?} in {to:?}");
            }
            if let Some(quality) = kind.hexproof_from() {
                assert!(chars.hexproof_from.has(quality), "{kind:?} in {to:?}");
            }
        }
    }
    assert_eq!(CounterKind::TrampleOverPlaneswalkers.keyword(), Some(Keyword::TrampleOverPlaneswalkers));
}
