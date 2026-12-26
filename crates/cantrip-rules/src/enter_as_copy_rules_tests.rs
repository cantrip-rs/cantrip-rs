//! Static abilities that have other permanents enter as a copy (`CardDef::enter_as_copy_rules`, CR 614.1c, 616.1c, 707.5), over
//! test cards shaped like Essence of the Wild's "Creatures you control enter as a copy of this creature": which entries it
//! applies to, judged as they would exist on the battlefield (CR 614.12) - tokens and face-down permanents among them - and that
//! what the permanent becomes is judged in its turn (CR 614.17d). The scenarios show the order its controller chooses.

use crate::ops;
use crate::{Cx, Game, Setup};
use cantrip_api::*;

const P0: PlayerId = PlayerId(0);
const P1: PlayerId = PlayerId(1);

fn creatures_as_this(q: &dyn Query, me: &Asker, entering: &Entering) -> Option<ObjectId> {
    (entering.controller == me.controller && q.chars(entering.object).is(CardType::Creature)).then_some(me.source)
}

/// "Creatures you control enter as a copy of this creature."
static ESSENCE: CardDef = CardDef {
    name: "Copy Entry Test Essence",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(6),
    toughness: Some(6),
    enter_as_copy_rules: &[creatures_as_this],
    ..CardDef::BLANK
};
static BEAR: CardDef = CardDef {
    name: "Copy Entry Test Bear",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    ..CardDef::BLANK
};
static RELIC: CardDef = CardDef { name: "Copy Entry Test Relic", types: TypeSet::of(&[CardType::Artifact]), ..CardDef::BLANK };
/// The values of a permanent put onto the battlefield face down (CR 708.2a).
static FACE_DOWN: CardDef = CardDef { name: "", face_down: true, has_cost: false, ..BEAR };
/// A land creature with the ability, which nothing can enter as under the Worms.
static GROVE: CardDef = CardDef { name: "Copy Entry Test Grove", types: TypeSet::of(&[CardType::Land, CardType::Creature]), ..ESSENCE };

fn lands_cant_enter(q: &dyn Query, _: &Asker, permanent: ObjectId) -> bool {
    !q.chars(permanent).is(CardType::Land)
}

/// "Lands can't enter the battlefield."
static WORMS: CardDef = CardDef {
    name: "Copy Entry Test Worms",
    types: TypeSet::of(&[CardType::Enchantment]),
    permanent_enter_rules: &[lands_cant_enter],
    ..CardDef::BLANK
};

/// P0's precombat main phase with `there` on P0's battlefield.
fn game(there: &[&'static CardDef]) -> (Game, &'static CardTable) {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&ESSENCE, &BEAR, &RELIC, &FACE_DOWN, &GROVE, &WORMS])));
    let mut game = Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
    game.state.update_turn(|t| {
        t.active = P0;
        t.priority = P0;
        t.set_step(Step::PrecombatMain);
    });
    for def in there {
        put(&mut game, table, def, Zone::BATTLEFIELD, P0);
    }
    (game, table)
}

fn put(game: &mut Game, table: &CardTable, def: &'static CardDef, zone: Zone, controller: PlayerId) -> ObjectId {
    let id = game.state.push_obj(Obj::new(table.id_of(def), controller, zone));
    let timestamp = game.state.timestamp();
    game.state.update_obj(id, |o| o.timestamp = timestamp);
    game.state.zone_push(zone, id);
    game.state.see_statics();
    id
}

fn cx(game: &mut Game) -> Cx<'_> {
    Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

/// The power of what `def`'s card, in `player`'s hand, is once it is put onto the battlefield, None where it stayed.
fn entered(cx: &mut Cx, def: &'static CardDef, table: &CardTable, player: PlayerId) -> Option<i32> {
    let id = put(cx.g, table, def, Zone::hand(player), player);
    ops::put_onto_battlefield(cx, &[(id, player, false)], ZoneReason::Other).expect("nothing is asked");
    let new = cx.s().obj(id).became?;
    cx.chars(new).power.or(Some(0))
}

/// A creature entering under the ability's controller is a copy of its source; an opponent's, and an artifact, is not (CR 614.12).
#[test]
fn a_creature_you_control_enters_as_the_copy_and_nothing_else_does() {
    let (mut game, table) = game(&[&ESSENCE]);
    let mut cx = cx(&mut game);
    assert_eq!(entered(&mut cx, &BEAR, table, P0), Some(6));
    assert_eq!(entered(&mut cx, &BEAR, table, P1), Some(2));
    assert_eq!(entered(&mut cx, &RELIC, table, P0), Some(0));
}

/// Two of them, alike, are one thing to do: nothing is asked (CR 616.1).
#[test]
fn two_that_give_the_same_values_ask_nothing() {
    let (mut game, table) = game(&[&ESSENCE, &ESSENCE]);
    let mut cx = cx(&mut game);
    assert_eq!(entered(&mut cx, &BEAR, table, P0), Some(6));
}

/// A token enters as the copy too: "creatures", not "nontoken creatures" (CR 111.7, 614.12).
#[test]
fn a_token_enters_as_the_copy() {
    let (mut game, table) = game(&[&ESSENCE]);
    let mut cx = cx(&mut game);
    let bears = ops::create_token_copies(&mut cx, Copiable::of(table.id_of(&BEAR)), P0, 1).expect("nothing is asked");
    assert_eq!(bears.iter().map(|&id| cx.chars(id).power).collect::<Vec<_>>(), [Some(6)]);
    assert!(cx.s().obj(bears[0]).token);
}

/// A permanent entering face down is a creature entering, so it is a copy, which being face down hides (CR 708.10): a 2/2 until
/// it is turned face up, and the copy then.
#[test]
fn a_face_down_permanent_is_the_copy_once_it_is_turned_face_up() {
    let (mut game, table) = game(&[&ESSENCE]);
    let bear = put(&mut game, table, &BEAR, Zone::hand(P0), P0);
    let mut cx = cx(&mut game);
    let id = ops::put_onto_battlefield_face_down_as(&mut cx, bear, P0, table.id_of(&FACE_DOWN)).expect("nothing is asked").expect("it entered");
    assert!(cx.s().obj(id).face_down);
    assert_eq!(cx.chars(id).power, Some(2));
    ops::turn_face_up(&mut cx, id, P0);
    assert_eq!((cx.s().obj(id).face_down, cx.chars(id).power), (false, Some(6)));
}

/// What it enters as is judged in its turn (CR 614.17d): a creature that would be a copy of a land can't enter where lands can't,
/// and stays where it is.
#[test]
fn one_that_would_be_a_land_stays_where_lands_cant_enter() {
    let (mut game, table) = game(&[&GROVE, &WORMS]);
    let mut cx = cx(&mut game);
    assert_eq!(entered(&mut cx, &BEAR, table, P0), None);
}
