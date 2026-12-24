//! Several instances of modular on one permanent (CR 702.43b), over test cards, as no card prints or gives a second one: each
//! puts its own counters on the permanent as it enters, and each triggers as it dies, moving all of the permanent's +1/+1
//! counters, whichever instance put them there.

use cantrip_api::*;
use cantrip_mechanics::modular;
use cantrip_mechanics::replacements::plus_one_counters_apply_to_proposal;
use cantrip_rules::{Game as RulesGame, Setup};
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);

fn enters_twice(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    modular::enters::<1>(g, entering)?;
    modular::enters::<2>(g, entering)
}

/// Modular 1 and modular 2 on a creature whose three counters leave it with toughness 0: it dies as it arrives (CR 704.5f).
static TWICE: CardDef = CardDef {
    name: "Modular Test Twice",
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    power: Some(0),
    toughness: Some(-3),
    text: "Modular 1. Modular 2",
    enters: Some(enters_twice),
    abilities: &[modular::TRIGGER, modular::TRIGGER],
    ..CardDef::BLANK
};

static MYR: CardDef = CardDef {
    name: "Modular Test Myr",
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    ..CardDef::BLANK
};

fn by_modular(q: &dyn Query, _: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Counters(_)) && modular::is_putting_counters(q)
}

static ONE_MORE: CardDef = CardDef {
    name: "Modular Test One More",
    types: TypeSet::of(&[CardType::Enchantment]),
    replacements: &[replacement(ReplacementKind::Counters, by_modular, plus_one_counters_apply_to_proposal, "one more for a modular ability")],
    ..CardDef::BLANK
};

static FILLER: CardDef = CardDef { name: "Modular Test Filler", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

/// TWICE is cast and dies as it enters, each "you may" answered yes: its last counters, and the Myr's once all is done.
fn counters_moved(one_more: bool) -> (i32, i32) {
    let cards: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, &TWICE, &MYR, &ONE_MORE])));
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
    let mut put = |def, zone| {
        let id = g.state.push_obj(Obj::new(cards.id_of(def), YOU, zone));
        g.state.zone_push(zone, id);
        id
    };
    let myr = put(&MYR, Zone::BATTLEFIELD);
    if one_more {
        put(&ONE_MORE, Zone::BATTLEFIELD);
    }
    let card = put(&TWICE, Zone::hand(YOU));
    g.run();
    let mut cast = false;
    for _ in 0..40 {
        let r = g.pending().cloned().expect("a question");
        let reply = match &r.kind {
            RequestKind::Priority { options } if !cast => {
                cast = true;
                Answer::Act(Action::of(options.iter().find(|o| o.kind == ActionKind::CastSpell && o.source == Some(card)).expect("the cast is offered")))
            }
            RequestKind::Priority { .. } if g.state.stack.is_empty() => break,
            RequestKind::Priority { .. } => Answer::Pass,
            RequestKind::PayCosts { options, .. } => {
                Answer::Act(Action::of(options.iter().find(|o| o.kind == ActionKind::ConfirmCasting).expect("it costs nothing")))
            }
            RequestKind::OrderTriggers { sources, .. } => Answer::Order((0..sources.len() as u32).collect()),
            RequestKind::May { .. } => Answer::Yes,
            other => panic!("unexpected question {other:?}"),
        };
        g.answer(r.id, r.player, reply).expect("a legal answer");
        g.run();
    }
    let had = g.log.iter().find_map(|record| match record.event {
        Event::ZoneChange { old, from, .. } if from == Zone::BATTLEFIELD => Some(g.state.obj(old).counters(CounterKind::PlusOne)),
        _ => None,
    });
    (had.expect("it died"), g.state.obj(myr).counters(CounterKind::PlusOne))
}

#[test]
fn each_of_two_modular_abilities_puts_its_counters_and_moves_them_all() {
    assert_eq!(counters_moved(false), (3, 6));
}

#[test]
fn each_of_two_modular_abilities_is_a_modular_trigger_putting_counters() {
    assert_eq!(counters_moved(true), (3, 8));
}
