//! "Non-Human Werewolves you control can't transform" (Immerwolf): `CardDef::transform_bans` (CR 101.2, 701.27), over test
//! cards. It stops an instruction to transform and an instruction to convert (CR 701.28g), and day turning a nightbound
//! permanent over (CR 702.145f) until nothing forbids it; it is no ability of the permanent (CR 113.1a, 613.1f), and a source
//! that lost its abilities makes no such rule.

use crate::{Cx, Game, Setup, day_night, ops};
use cantrip_api::*;

/// "Creatures can't transform."
fn creatures(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature)
}

static KEEPER: CardDef =
    CardDef { name: "Transform Rule Test Keeper", types: TypeSet::of(&[CardType::Enchantment]), transform_bans: &[creatures], ..CardDef::BLANK };
static OTHER_FACE: CardDef = CardDef { name: "Transform Rule Test Beast", has_cost: false, ..FACE };
static FACE: CardDef =
    CardDef { name: "Transform Rule Test Person", types: TypeSet::of(&[CardType::Creature]), power: Some(2), toughness: Some(2), ..CardDef::BLANK };
static TURNER: CardDef = CardDef { back: Some(&OTHER_FACE), ..FACE };
static NIGHT_FACE: CardDef =
    CardDef { name: "Transform Rule Test Howler", has_cost: false, keywords: Keywords::of(&[Keyword::Nightbound]), ..FACE };
static DAY_FACE: CardDef =
    CardDef { name: "Transform Rule Test Villager", keywords: Keywords::of(&[Keyword::Daybound]), back: Some(&NIGHT_FACE), ..FACE };

const YOU: PlayerId = PlayerId(0);

fn game() -> Game {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&KEEPER, &TURNER, &OTHER_FACE, &DAY_FACE, &NIGHT_FACE])));
    Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() })
}

fn permanent(game: &mut Game, def: &'static CardDef) -> ObjectId {
    let id = game.state.push_obj(Obj::new(game.cards.id_of(def), YOU, Zone::BATTLEFIELD));
    game.state.zone_push(Zone::BATTLEFIELD, id);
    id
}

fn lose_all_abilities(game: &mut Game, id: ObjectId) {
    let timestamp = game.state.timestamp();
    game.state.effect_push(ContinuousEffect { source: id, controller: YOU, timestamp, affected: id, kind: EffectKind::LoseAllAbilities, duration: Duration::EndOfTurn, words: Words::NONE });
}

fn cx(game: &mut Game) -> Cx<'_> {
    Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

#[test]
fn a_permanent_that_cant_transform_neither_transforms_nor_converts_even_without_abilities() {
    let mut game = game();
    permanent(&mut game, &KEEPER);
    let turner = permanent(&mut game, &TURNER);
    lose_all_abilities(&mut game, turner);
    ops::transform(&mut cx(&mut game), turner, None).expect("nothing is asked");
    assert!(!ops::convert(&mut cx(&mut game), turner).expect("nothing is asked"));
    assert!(!game.state.obj(turner).transformed);
}

#[test]
fn a_source_that_lost_its_abilities_keeps_nothing_from_transforming() {
    let mut game = game();
    let keeper = permanent(&mut game, &KEEPER);
    let turner = permanent(&mut game, &TURNER);
    lose_all_abilities(&mut game, keeper);
    ops::transform(&mut cx(&mut game), turner, None).expect("nothing is asked");
    assert!(game.state.obj(turner).transformed);
}

#[test]
fn day_turns_a_nightbound_permanent_over_only_once_nothing_says_it_cant_transform() {
    let mut game = game();
    let keeper = permanent(&mut game, &KEEPER);
    let howler = permanent(&mut game, &DAY_FACE);
    game.state.update_obj(howler, |o| o.transformed = true);
    game.state.update_turn(|t| t.day_night = DayNight::Day);
    let nightbound = [day_night::Bound { id: howler, daybound: false }];
    assert!(!day_night::apply(&mut cx(&mut game), &nightbound).expect("nothing is asked"));
    assert!(game.state.obj(howler).transformed);
    lose_all_abilities(&mut game, keeper);
    assert!(day_night::apply(&mut cx(&mut game), &nightbound).expect("nothing is asked"));
    assert!(!game.state.obj(howler).transformed);
}
