//! The city's blessing given by a spell's ascend (`designations::ascend`, CR 702.131a), over test cards none of which has the keyword.

use crate::{Cx, Game, Setup};
use cantrip_api::*;

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

static ROCK: CardDef = CardDef { name: "Ascend Test Rock", types: TypeSet::of(&[CardType::Artifact]), ..CardDef::BLANK };

fn game_with(yours: usize, theirs: usize) -> Game {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&ROCK])));
    let mut game = Game::new(table, &Setup { decks: vec![vec![table.id_of(&ROCK); 10]; 2], ..Default::default() });
    for owner in std::iter::repeat_n(YOU, yours).chain(std::iter::repeat_n(THEM, theirs)) {
        let id = game.state.push_obj(Obj::new(table.id_of(&ROCK), owner, Zone::BATTLEFIELD));
        game.state.zone_push(Zone::BATTLEFIELD, id);
    }
    game.state.see_statics();
    game
}

fn cx(game: &mut Game) -> Cx<'_> {
    Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

/// Ten permanents that player controls give the blessing, once; nine don't, whatever another player has, and nobody else gets it.
#[test]
fn ten_permanents_of_that_player_give_the_blessing() {
    for (yours, theirs, given) in [(9, 12, false), (10, 0, true), (11, 12, true)] {
        let mut g = game_with(yours, theirs);
        assert_eq!(crate::designations::ascend(&mut cx(&mut g), YOU), given);
        assert_eq!((g.state.player(YOU).citys_blessing, g.state.player(THEM).citys_blessing), (given, false));
        assert!(!crate::designations::ascend(&mut cx(&mut g), YOU), "a player gets it once");
    }
}

/// "For the rest of the game" (CR 702.131a): the permanents gone, the blessing stays.
#[test]
fn the_blessing_outlasts_the_permanents() {
    let mut g = game_with(10, 0);
    cantrip_api::Game::ascend(&mut cx(&mut g), YOU);
    let first = g.state.battlefield()[0];
    crate::ops::move_to(&mut cx(&mut g), first, Zone::graveyard(YOU));
    assert_eq!(g.state.battlefield().len(), 9);
    assert!(g.state.player(YOU).citys_blessing);
}

/// Ten permanents alone give nothing (CR 702.131): the state-based check looks for a permanent with ascend.
#[test]
fn ten_permanents_without_ascend_give_nothing() {
    let mut g = game_with(10, 0);
    assert!(!crate::designations::keyword_designations(&mut cx(&mut g)));
    assert!(!g.state.player(YOU).citys_blessing);
}
