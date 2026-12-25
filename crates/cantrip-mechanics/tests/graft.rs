//! Two instances of graft on one permanent (CR 702.58b), over test cards, as no card prints or gives a second one: each puts its
//! own counters on the permanent as it enters, and each triggers for a creature that enters and moves a counter of its own.

use cantrip_api::*;
use cantrip_mechanics::{effects, graft::graft};
use cantrip_rules::{Game as RulesGame, Setup};
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);

fn enters_twice(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    effects::enters_with_plus_one_counters::<1>(g, entering)?;
    effects::enters_with_plus_one_counters::<2>(g, entering)
}

/// Graft 1 and graft 2.
static TWICE: CardDef = CardDef {
    name: "Graft Test Twice",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(0),
    text: "Graft 1. Graft 2",
    enters: Some(enters_twice),
    abilities: &[graft("Graft 1"), graft("Graft 2")],
    ..CardDef::BLANK
};
static MYR: CardDef =
    CardDef { name: "Graft Test Myr", types: TypeSet::of(&[CardType::Creature]), power: Some(1), toughness: Some(1), ..CardDef::BLANK };
static FILLER: CardDef = CardDef { name: "Graft Test Filler", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

/// TWICE is cast, then the Myr. `answers` are given in turn to each "you may": the +1/+1 counters on each once all is done, and how
/// many times a counter was offered.
fn grafted(answers: [Answer; 2]) -> (i32, i32, usize) {
    let cards: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, &TWICE, &MYR])));
    let deck = || vec![cards.id_of(&FILLER); 20];
    let mut g = RulesGame::new(cards, &Setup { decks: vec![deck(), deck()], ..Default::default() });
    g.verify = true;
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    g.state.update_turn(|t| {
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    g.state.frame_push(Frame::new(FrameKind::Priority));
    let mut to_cast = [&MYR, &TWICE]
        .map(|def| {
            let id = g.state.push_obj(Obj::new(cards.id_of(def), YOU, Zone::hand(YOU)));
            g.state.zone_push(Zone::hand(YOU), id);
            id
        })
        .to_vec();
    let mut offered = 0;
    for _ in 0..60 {
        g.run();
        let r = g.pending().cloned().expect("a question");
        let reply = match &r.kind {
            RequestKind::Priority { options } if g.state.stack.is_empty() => {
                let Some(card) = to_cast.pop() else { break };
                Answer::Act(Action::of(options.iter().find(|o| o.kind == ActionKind::CastSpell && o.source == Some(card)).expect("the cast is offered")))
            }
            RequestKind::Priority { .. } => Answer::Pass,
            RequestKind::PayCosts { options, .. } => {
                Answer::Act(Action::of(options.iter().find(|o| o.kind == ActionKind::ConfirmCasting).expect("it costs nothing")))
            }
            RequestKind::OrderTriggers { sources, .. } => Answer::Order((0..sources.len() as u32).collect()),
            RequestKind::May { .. } => {
                offered += 1;
                answers[offered - 1].clone()
            }
            other => panic!("unexpected question {other:?}"),
        };
        g.answer(r.id, r.player, reply).expect("a legal answer");
    }
    let on = |def: &'static CardDef| {
        let id = g.state.battlefield().iter().copied().find(|&id| g.state.obj(id).card == cards.id_of(def)).expect("it is on the battlefield");
        g.state.obj(id).counters(CounterKind::PlusOne)
    };
    (on(&TWICE), on(&MYR), offered)
}

#[test]
fn each_of_two_graft_abilities_enters_with_its_counters_and_moves_one() {
    assert_eq!(grafted([Answer::Yes, Answer::Yes]), (1, 2, 2));
}

#[test]
fn each_of_two_graft_abilities_is_its_own_choice() {
    assert_eq!(grafted([Answer::No, Answer::Yes]), (2, 1, 2));
}
