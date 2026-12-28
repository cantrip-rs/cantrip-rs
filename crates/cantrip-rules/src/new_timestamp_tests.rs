//! A permanent already on the battlefield given a new timestamp (CR 613.7e-g, `GameState::give_new_timestamp`), over test
//! cards: one turned face up or face down (CR 613.7f) or transformed (CR 613.7g) has a timestamp later than every effect created before,
//! and so do the effects of its static abilities (CR 613.7a) - its "other creatures you control have flying" gives a Bear
//! flying over an earlier "loses flying", and a later one still takes it. Keyword counters it entered with keep their own
//! (CR 613.7c). One that phases in gets none (CR 702.26d).

use crate::{Cx, Game, Setup, ops};
use cantrip_api::*;

const YOU: PlayerId = PlayerId(0);

fn others_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    affected != source && q.controller(affected) == q.controller(source) && so_far.is(CardType::Creature)
}

fn flying(_: &dyn LayerQuery, _: ObjectId, c: &mut Chars) {
    c.keywords = c.keywords.with(Keyword::Flying);
}

const GRANT: StaticDef = static_ability(Layer::Ability, others_you_control, flying, "Other creatures you control have flying.");

/// "Other creatures you control have flying": a 2/2 creature card, manifested and turned face up for its mana cost.
static GIVER: CardDef = CardDef {
    name: "Timestamp Test Giver",
    cost: mana("{2}"),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    statics: &[GRANT],
    text: "Other creatures you control have flying.",
    ..CardDef::BLANK
};

/// A double-faced card with the same grant on each face.
static BACK: CardDef = CardDef {
    name: "Timestamp Test Back",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(4),
    toughness: Some(4),
    statics: &[GRANT],
    text: "Other creatures you control have flying.",
    ..CardDef::BLANK
};
static FRONT: CardDef = CardDef {
    name: "Timestamp Test Front",
    cost: mana("{2}"),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    statics: &[GRANT],
    text: "Other creatures you control have flying.",
    back: Some(&BACK),
    ..CardDef::BLANK
};

static BEAR: CardDef = CardDef {
    name: "Timestamp Test Bear",
    cost: mana("{1}{G}"),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    ..CardDef::BLANK
};

fn game() -> Game {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&GIVER, &FRONT, &BACK, &BEAR])));
    let mut game = Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
    game.state.update_turn(|t| {
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    game.verify = true;
    game
}

fn cx(game: &mut Game) -> Cx<'_> {
    Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

/// `def`'s card in `YOU`'s hand.
fn in_hand(cx: &mut Cx, def: &'static CardDef) -> ObjectId {
    let card = cx.cards().id_of(def);
    let id = cx.st().push_obj(Obj::new(card, YOU, Zone::hand(YOU)));
    cx.st().zone_push(Zone::hand(YOU), id);
    id
}

/// `def`'s card put onto the battlefield under `YOU`'s control, with the counters `with` lists.
fn onto_battlefield(cx: &mut Cx, def: &'static CardDef, with: &[(CounterKind, i32)]) -> ObjectId {
    let card = in_hand(cx, def);
    ops::put_onto_battlefield_with(cx, &[(card, YOU, false)], ZoneReason::Other, with).expect("nothing is asked")[0]
}

/// An effect created now, until end of turn: `id` loses flying (layer 6).
fn loses_flying(cx: &mut Cx, id: ObjectId) {
    cantrip_api::Game::add_effect(cx, id, id, EffectKind::LoseKeywords(Keywords::of(&[Keyword::Flying])), Duration::EndOfTurn);
}

fn flies(cx: &Cx, id: ObjectId) -> bool {
    cx.chars(id).keywords.has(Keyword::Flying)
}

/// CR 613.7f, 708.8: the manifested Giver turned face up has a timestamp later than the Bear's "loses flying", and its grant
/// with it (CR 613.7a), so the Bear flies; a "loses flying" created after that takes it again.
#[test]
fn a_permanent_turned_face_up_grants_over_an_earlier_effect_and_under_a_later_one() {
    let mut game = game();
    let mut cx = cx(&mut game);
    let bear = onto_battlefield(&mut cx, &BEAR, &[]);
    let card = in_hand(&mut cx, &GIVER);
    let giver = ops::put_onto_battlefield_face_down(&mut cx, card, YOU, FaceDown::Manifested, false).expect("nothing is asked").expect("it is manifested");
    loses_flying(&mut cx, bear);
    assert!(!flies(&cx, bear));
    let was = cx.s().obj(giver).timestamp;
    ops::turn_face_up(&mut cx, giver, YOU);
    assert!(!cx.s().obj(giver).face_down);
    assert!(cx.s().obj(giver).timestamp > was && cx.s().effects.iter().all(|e| e.timestamp < cx.s().obj(giver).timestamp));
    assert!(flies(&cx, bear), "the Giver's grant is later than the Bear's loss");
    assert!(!flies(&cx, giver), "\"other\": the Giver is not given it");
    loses_flying(&mut cx, bear);
    assert!(!flies(&cx, bear), "a loss later than the grant takes it");
}

/// CR 613.7g: the same grant on each face of a double-faced permanent. Under a "loses flying" created after the permanent
/// entered, the front face's grant (at its entering timestamp) gives the Bear nothing; transformed, the back face's grant
/// has the new timestamp and gives it flying. A later loss takes it, and transforming back gives it again.
#[test]
fn a_permanent_that_transforms_grants_over_an_earlier_effect_and_under_a_later_one() {
    let mut game = game();
    let mut cx = cx(&mut game);
    let bear = onto_battlefield(&mut cx, &BEAR, &[]);
    let dfc = onto_battlefield(&mut cx, &FRONT, &[]);
    assert!(flies(&cx, bear));
    loses_flying(&mut cx, bear);
    assert!(!flies(&cx, bear), "the front face's grant is earlier than the loss");
    let was = cx.s().obj(dfc).timestamp;
    ops::transform(&mut cx, dfc, None).expect("nothing is asked");
    assert!(cx.s().obj(dfc).transformed && cx.s().obj(dfc).timestamp > was);
    assert!(flies(&cx, bear), "the back face's grant is later than the loss");
    loses_flying(&mut cx, bear);
    assert!(!flies(&cx, bear), "a loss later than the grant takes it");
    ops::transform(&mut cx, dfc, None).expect("nothing is asked");
    assert!(!cx.s().obj(dfc).transformed);
    assert!(flies(&cx, bear), "transformed back, the front face's grant is the latest");
}

/// CR 613.7c: the flying counter the double-faced permanent entered with has the timestamp it was put on with, which the
/// permanent's new one does not move: "loses all abilities" created after it entered takes the counter's flying, and
/// still does once it has transformed.
#[test]
fn a_keyword_counter_it_entered_with_keeps_its_timestamp_as_it_transforms() {
    let mut game = game();
    let mut cx = cx(&mut game);
    let dfc = onto_battlefield(&mut cx, &FRONT, &[(CounterKind::Flying, 1)]);
    assert_eq!(cx.s().obj(dfc).counters(CounterKind::Flying), 1);
    assert!(flies(&cx, dfc));
    cantrip_api::Game::add_effect(&mut cx, dfc, dfc, EffectKind::LoseAllAbilities, Duration::EndOfTurn);
    assert!(!flies(&cx, dfc));
    let stamp = cx.s().counter_stamp(dfc, CounterKind::Flying);
    ops::transform(&mut cx, dfc, None).expect("nothing is asked");
    assert!(cx.s().obj(dfc).transformed);
    assert_eq!(cx.s().counter_stamp(dfc, CounterKind::Flying), stamp);
    assert!(!flies(&cx, dfc), "the counter's flying is still earlier than the loss");
}

/// CR 122.1b, 702.83a: each exalted counter gives the permanent one exalted, a triggered ability. CR 613.1f, 613.7c: it is given in
/// layer 6 at the timestamp of the counters, so "loses all abilities" takes it from those put on before, and one put on
/// after gives the counters there one new timestamp, so all of them give it again. With the counters gone it is gone.
#[test]
fn each_exalted_counter_gives_one_exalted_at_the_timestamp_of_the_counters() {
    let mut game = game();
    let mut cx = cx(&mut game);
    let bear = onto_battlefield(&mut cx, &BEAR, &[(CounterKind::Exalted, 1)]);
    let exalted = AbilityRef { card: cx.cards().intrinsic, index: intrinsic::EXALTED };
    let instances = |cx: &Cx| cx.chars(bear).abilities().filter(|&a| a == exalted).count();
    assert_eq!(instances(&cx), 1);
    cx.acting_as(PlayerId(0), |cx| cantrip_api::Game::add_counters(cx, bear, CounterKind::Exalted, 1));
    assert_eq!(instances(&cx), 2);
    cantrip_api::Game::add_effect(&mut cx, bear, bear, EffectKind::LoseAllAbilities, Duration::EndOfTurn);
    assert_eq!(instances(&cx), 0);
    cx.acting_as(PlayerId(0), |cx| cantrip_api::Game::add_counters(cx, bear, CounterKind::Exalted, 1));
    assert_eq!(instances(&cx), 3);
    cx.acting_as(PlayerId(0), |cx| cantrip_api::Game::remove_counters(cx, bear, CounterKind::Exalted, 3));
    assert_eq!(instances(&cx), 0);
}

/// Phasing in gives no new timestamp (CR 702.26d: the permanent never left; nothing in CR 613.7 names phasing): the Giver
/// phases out, the Bear's "loses flying" is created, and the Giver phases in with the timestamp it had, so its grant is
/// still earlier than the loss and the Bear does not fly.
#[test]
fn a_permanent_that_phases_in_keeps_its_timestamp() {
    let mut game = game();
    let mut cx = cx(&mut game);
    let bear = onto_battlefield(&mut cx, &BEAR, &[]);
    let giver = onto_battlefield(&mut cx, &GIVER, &[]);
    assert!(flies(&cx, bear));
    let was = cx.s().obj(giver).timestamp;
    crate::phasing::phase_out(&mut cx, &[giver], None, false);
    assert!(cx.s().obj(giver).zone.is(ZoneKind::PhasedOut));
    loses_flying(&mut cx, bear);
    crate::phasing::untap_step(&mut cx, YOU);
    assert!(cx.s().obj(giver).zone.is(ZoneKind::Battlefield));
    assert!(!flies(&cx, bear), "the Giver's grant is still earlier than the Bear's loss");
    assert_eq!(cx.s().obj(giver).timestamp, was);
}

/// The new timestamp is journalled: undone, the permanent has the one it had, and so do its counters.
#[test]
fn a_new_timestamp_is_undone_with_the_rest() {
    let mut game = game();
    let mut cx = cx(&mut game);
    let dfc = onto_battlefield(&mut cx, &FRONT, &[(CounterKind::Flying, 1)]);
    let (was, stamps) = (cx.s().obj(dfc).timestamp, cx.s().counter_stamps.clone());
    let mark = cx.s().mark();
    ops::transform(&mut cx, dfc, None).expect("nothing is asked");
    assert!(cx.s().obj(dfc).timestamp > was);
    cx.st().rollback(mark);
    assert_eq!(cx.s().obj(dfc).timestamp, was);
    assert_eq!(cx.s().counter_stamps, stamps);
}

/// CR 708.2a, 613.7f: the Giver turned face down is the same object, a 2/2 creature with no text, name, mana cost or colors, with a
/// new timestamp; its grant stops with its text, and its counters stay. Turned face up it is the Giver again. Turning a
/// face-down permanent face down does nothing (CR 708.2b): it keeps the timestamp it had.
#[test]
fn a_permanent_turned_face_down_is_a_plain_two_two_with_a_new_timestamp() {
    let mut game = game();
    let mut cx = cx(&mut game);
    let bear = onto_battlefield(&mut cx, &BEAR, &[]);
    let giver = onto_battlefield(&mut cx, &GIVER, &[(CounterKind::PlusOne, 1)]);
    assert!(flies(&cx, bear));
    let was = cx.s().obj(giver).timestamp;
    let mark = cx.s().mark();
    let morphed = cx.cards().id_of(&intrinsic::MORPHED);
    ops::turn_face_down(&mut cx, &[giver], morphed);
    let c = cx.chars(giver);
    assert_eq!((c.name, c.power, c.toughness, cx.cards().get(c.card).has_cost), ("", Some(3), Some(3), false));
    assert!(c.is(CardType::Creature) && cx.cards().get(c.card).text.is_empty());
    assert!(!flies(&cx, bear), "its text is gone, and the grant with it");
    let down = cx.s().obj(giver).timestamp;
    assert!(cx.s().obj(giver).face_down && down > was);
    ops::turn_face_down(&mut cx, &[giver], morphed);
    assert_eq!(cx.s().obj(giver).timestamp, down, "nothing happens to a face-down permanent");
    ops::turn_face_up(&mut cx, giver, YOU);
    assert!(!cx.s().obj(giver).face_down && cx.chars(giver).name == "Timestamp Test Giver");
    assert!(flies(&cx, bear));
    cx.st().rollback(mark);
    assert!(!cx.s().obj(giver).face_down && cx.s().obj(giver).timestamp == was, "it is undone with the rest");
}

/// CR 712.13: a double-faced permanent can't be turned face down, whichever face is up. Nor is a card that is not on the
/// battlefield.
#[test]
fn a_double_faced_permanent_is_not_turned_face_down() {
    let mut game = game();
    let mut cx = cx(&mut game);
    let dfc = onto_battlefield(&mut cx, &FRONT, &[]);
    let was = cx.s().obj(dfc).timestamp;
    let morphed = cx.cards().id_of(&intrinsic::MORPHED);
    ops::turn_face_down(&mut cx, &[dfc], morphed);
    assert!(!cx.s().obj(dfc).face_down && cx.s().obj(dfc).timestamp == was);
    ops::transform(&mut cx, dfc, None).expect("nothing is asked");
    ops::turn_face_down(&mut cx, &[dfc], morphed);
    assert!(!cx.s().obj(dfc).face_down);
    let card = in_hand(&mut cx, &GIVER);
    ops::turn_face_down(&mut cx, &[card], morphed);
    assert!(!cx.s().obj(card).face_down);
}
