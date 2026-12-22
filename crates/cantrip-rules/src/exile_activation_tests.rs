//! An activated ability of a card's own that functions while the card is exiled (CR 113.6b; Greater Gargadon's), over test
//! cards: it is offered to the card's owner there and nowhere else, only while its condition holds, and an exiled card whose
//! ability functions on the battlefield is offered nothing.

use crate::actions::payable_options;
use crate::{Cx, Game, Setup, counters};
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

static FILLER: CardDef = CardDef { name: "Exile Test Filler", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

fn has_time(q: &dyn Query, asker: &Asker) -> bool {
    q.state().obj(asker.source).counters(CounterKind::Time) > 0
}

/// "{0}: Remove a time counter from this card. Activate only if this card is exiled with a time counter on it."
static SLEEPER: CardDef = CardDef {
    name: "Exile Test Sleeper",
    has_cost: false,
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[ability(Cost::NONE, wake, "{0}: Remove a time counter from this card.").from(ZoneKind::Exile).condition(has_time)],
    ..CardDef::BLANK
};

/// The same ability with no zone named: it functions on the battlefield only (CR 113.6).
static STATUE: CardDef = CardDef {
    name: "Exile Test Statue",
    abilities: &[ability(Cost::NONE, wake, "{0}: Remove a time counter from this permanent.").condition(has_time)],
    ..SLEEPER
};

fn wake(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    g.remove_counters(item.object, CounterKind::Time, 1);
    Ok(())
}

/// Your precombat main phase with priority, nothing anywhere.
fn game() -> Game {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, &SLEEPER, &STATUE])));
    let deck = || vec![table.id_of(&FILLER); 20];
    let mut g = Game::new(table, &Setup { decks: vec![deck(), deck()], ..Default::default() });
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    g.state.update_turn(|t| {
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    g.state.frame_push(Frame::new(FrameKind::Priority));
    g.state.update_player(YOU, |p| p.turn_began = 1);
    g
}

/// `def`, `owner`'s, in `zone` with `time` time counters.
fn put(g: &mut Game, def: &'static CardDef, owner: PlayerId, zone: Zone, time: i32) -> ObjectId {
    let id = g.state.push_obj(Obj::new(g.cards.id_of(def), owner, zone));
    g.state.zone_push(zone, id);
    counters::put(&mut cx(g), id, CounterKind::Time, time, owner, counters::How::Effect);
    id
}

fn cx(game: &mut Game) -> Cx<'_> {
    Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

fn offered(g: &mut Game, player: PlayerId, source: ObjectId) -> bool {
    payable_options(&mut cx(g), player).iter().any(|o| o.source == Some(source))
}

#[test]
fn an_exiled_cards_own_ability_that_functions_there_is_offered_to_its_owner_alone() {
    let mut g = game();
    let mine = put(&mut g, &SLEEPER, YOU, Zone::exile(YOU), 1);
    let theirs = put(&mut g, &SLEEPER, THEM, Zone::exile(THEM), 1);
    assert!(offered(&mut g, YOU, mine));
    assert!(!offered(&mut g, YOU, theirs), "its owner is the one who may activate it (CR 602.2)");
    assert!(offered(&mut g, THEM, theirs));
}

#[test]
fn it_is_not_offered_in_another_zone_nor_while_its_condition_fails() {
    let mut g = game();
    let bare = put(&mut g, &SLEEPER, YOU, Zone::exile(YOU), 0);
    let field = put(&mut g, &SLEEPER, YOU, Zone::BATTLEFIELD, 1);
    let grave = put(&mut g, &SLEEPER, YOU, Zone::graveyard(YOU), 1);
    let hand = put(&mut g, &SLEEPER, YOU, Zone::hand(YOU), 1);
    for (id, where_) in [(bare, "with no time counter"), (field, "on the battlefield"), (grave, "in a graveyard"), (hand, "in a hand")] {
        assert!(!offered(&mut g, YOU, id), "{where_}");
    }
}

#[test]
fn an_exiled_card_whose_ability_names_no_zone_is_offered_nothing() {
    let mut g = game();
    let statue = put(&mut g, &STATUE, YOU, Zone::exile(YOU), 1);
    let field = put(&mut g, &STATUE, YOU, Zone::BATTLEFIELD, 1);
    assert!(!offered(&mut g, YOU, statue));
    assert!(offered(&mut g, YOU, field));
}
