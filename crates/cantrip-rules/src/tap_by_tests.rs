//! Who taps a permanent (CR 701.26a): an effect that instructs a named player to tap one records that player as the tapper
//! (`Game::tap_together_by`), whoever controls the permanent or the effect; an ordinary tap stays the effect controller's.
use crate::{Cx, Game, Setup};
use cantrip_api::*;
const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);
static CREATURE: CardDef = CardDef { name: "Tap By Probe", types: TypeSet::of(&[CardType::Creature]), power: Some(2), toughness: Some(2), ..CardDef::BLANK };
fn game() -> (Game, ObjectId, ObjectId) {
    let table = Box::leak(Box::new(CardTable::new([&CREATURE])));
    let mut g = Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
    let mut put = || {
        let id = g.state.push_obj(Obj::new(table.id_of(&CREATURE), YOU, Zone::BATTLEFIELD));
        g.state.zone_push(Zone::BATTLEFIELD, id);
        id
    };
    let (a, b) = (put(), put());
    (g, a, b)
}
fn cx(g: &mut Game) -> Cx<'_> {
    Cx { g, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}
/// The player each `Event::Tapped` of `permanent` names, in order.
fn tappers(g: &Game, permanent: ObjectId) -> Vec<PlayerId> {
    g.log.iter().filter_map(|r| match r.event { Event::Tapped { permanent: p, player } if p == permanent => Some(player), _ => None }).collect()
}

#[test]
fn a_named_player_taps_a_permanent_another_player_controls() {
    let (mut g, mine, other) = game();
    // Your effect instructs THEM to tap a permanent YOU control: THEM is the tapper, neither its controller nor the effect's.
    cx(&mut g).acting_as(YOU, |cx| cantrip_api::Game::tap_together_by(cx, THEM, &[mine]));
    assert!(g.state.obj(mine).tapped);
    assert_eq!(tappers(&g, mine), vec![THEM], "the named player taps it");
    // An ordinary tap is unchanged: the effect's controller taps.
    cx(&mut g).acting_as(YOU, |cx| cantrip_api::Game::tap(cx, other));
    assert_eq!(tappers(&g, other), vec![YOU], "an ordinary tap is the effect controller's");
    // A tapped permanent can't be tapped again (CR 701.26a): no second event.
    cx(&mut g).acting_as(YOU, |cx| cantrip_api::Game::tap_together_by(cx, THEM, &[mine, other]));
    assert_eq!(tappers(&g, mine), vec![THEM]);
    assert_eq!(tappers(&g, other), vec![YOU]);
}
