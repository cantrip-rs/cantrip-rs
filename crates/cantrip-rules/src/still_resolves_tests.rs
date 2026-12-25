//! "This ability still resolves if its target becomes illegal" (Gilded Drake; `AbilityDef::resolves_without_legal_targets`):
//! a triggered ability whose every target has become illegal leaves the stack without effect (CR 608.2b) unless its text says
//! this (CR 101.1), and then its effect does what it can without the target. Over test cards played through the game's own
//! priority.

use crate::{Game, Setup};
use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};

const P0: PlayerId = PlayerId(0);
const P1: PlayerId = PlayerId(1);

/// "You gain hexproof until end of turn."
fn veil(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_player_effect(item.controller, item.object, EffectKind::PlayerHexproof, Duration::EndOfTurn);
    Ok(())
}
/// "Target opponent loses 1 life. You gain 1 life."
fn drain(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(p) = targets::player(g, item, 0) {
        g.lose_life(p, 1);
    }
    g.gain_life(item.controller, 1);
    Ok(())
}

static VEIL: CardDef = CardDef { name: "Still Resolves Test Veil", types: TypeSet::of(&[CardType::Instant]), spell: spell(&[], veil), ..CardDef::BLANK };
const TEXT: &str = "When this artifact enters, target opponent loses 1 life. You gain 1 life.";
static PLAIN: CardDef = CardDef {
    name: "Still Resolves Test Plain",
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[triggered(triggers::THIS_ENTERS, drain, TEXT).targets(&[targets::OPPONENT])],
    ..CardDef::BLANK
};
static STILL: CardDef = CardDef {
    name: "Still Resolves Test Still",
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[triggered(triggers::THIS_ENTERS, drain, TEXT).targets(&[targets::OPPONENT]).resolves_without_legal_targets()],
    ..CardDef::BLANK
};
static FILLER: CardDef = CardDef { name: "Still Resolves Test Filler", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

/// Runs the game, passing, until `player` has priority with (or without) something on the stack.
fn priority(g: &mut Game, player: PlayerId, stacked: usize) -> Request {
    for _ in 0..100 {
        g.run();
        let request = g.pending().cloned().expect("a question");
        let answer = match &request.kind {
            RequestKind::Priority { .. } if request.player == player && g.state.turn.step() == Step::PrecombatMain && g.state.stack.len() == stacked => return request,
            RequestKind::Priority { .. } => Answer::Pass,
            RequestKind::ChooseTarget { .. } => Answer::Targets(vec![Target::Player(P1)]),
            other => panic!("unexpected question {other:?}"),
        };
        g.answer(request.id, request.player, answer).unwrap();
    }
    panic!("the question never came");
}

fn cast(g: &mut Game, ask: &Request, def: &'static CardDef) {
    let RequestKind::Priority { options } = &ask.kind else { panic!("not a priority") };
    let card = g.cards.id_of(def);
    let option = options.iter().find(|o| o.kind == ActionKind::CastSpell && o.source.is_some_and(|s| g.state.obj(s).card == card)).expect("offered");
    g.answer(ask.id, ask.player, Answer::Act(Action::of(option))).unwrap();
}

/// The life totals once P0's `def` has entered, its trigger has targeted P1 and resolved, P1 having answered it with the veil if
/// `veiled`.
fn after(def: &'static CardDef, veiled: bool) -> (i32, i32) {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&VEIL, &PLAIN, &STILL, &FILLER])));
    let deck = |first: &'static CardDef| {
        let mut d = vec![table.id_of(first)];
        d.extend(std::iter::repeat_n(table.id_of(&FILLER), 30));
        d
    };
    let mut g = Game::new(table, &Setup { decks: vec![deck(def), deck(&VEIL)], ..Default::default() });
    g.verify = true;
    let ask = priority(&mut g, P0, 0);
    cast(&mut g, &ask, def);
    // The spell resolves, and its trigger waits on the stack.
    let ask = loop {
        let ask = priority(&mut g, P1, 1);
        if g.state.stack[0].kind == StackKind::Triggered {
            break ask;
        }
        g.answer(ask.id, P1, Answer::Pass).unwrap();
    };
    if veiled {
        cast(&mut g, &ask, &VEIL);
    }
    priority(&mut g, P0, 0);
    (g.state.player(P0).life, g.state.player(P1).life)
}

/// With its target legal, each does all it says.
#[test]
fn both_resolve_with_a_legal_target() {
    assert_eq!(after(&PLAIN, false), (21, 19));
    assert_eq!(after(&STILL, false), (21, 19));
}

/// With its only target illegal, the one that says it still resolves does its part without the target; the other does nothing.
#[test]
fn only_the_one_that_says_so_resolves_with_its_target_illegal() {
    assert_eq!(after(&PLAIN, true), (20, 20));
    assert_eq!(after(&STILL, true), (21, 20));
}
