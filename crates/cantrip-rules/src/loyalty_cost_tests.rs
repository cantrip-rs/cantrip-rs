//! CR 606.5: what a static ability adds to the cost of a loyalty ability ("cost an additional [+1] to activate",
//! `CostDelta::loyalty`) and the ability's own loyalty cost are one cost, determined before any counter moves (CR 601.2f by way
//! of 602.2b), on test-only cards.
use super::*;
use crate::Game as RulesGame;
use crate::advice::{Advice, looks_payable, option_costs};
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);
const PLUS: u8 = 0;
const ZERO: u8 = 1;
const MINUS_THREE: u8 = 2;
const MINUS_X: u8 = 3;

fn nothing(_: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> {
    Ok(())
}

static WALKER: CardDef = CardDef {
    name: "Loyalty cost walker",
    types: TypeSet::of(&[CardType::Planeswalker]),
    abilities: &[
        ability(loyalty(1), nothing, "+1: Nothing."),
        ability(loyalty(0), nothing, "0: Nothing."),
        ability(loyalty(-3), nothing, "\u{2212}3: Nothing."),
        ability(loyalty_minus_x(), nothing, "\u{2212}X: Nothing."),
    ],
    ..CardDef::BLANK
};

/// "Loyalty abilities you activate cost an additional [+1] to activate."
static ADDS_ONE: CardDef = CardDef {
    name: "Loyalty cost adds one",
    types: TypeSet::of(&[CardType::Creature]),
    toughness: Some(4),
    cost_changes: &[|q, source, player, costed, _| match costed {
        Costed::Ability(_, ability, _) if player == q.controller(source) && q.activated_ability(ability).is_some_and(|d| d.is_loyalty_ability()) => {
            CostDelta::loyalty(1)
        }
        _ => CostDelta::NONE,
    }],
    ..CardDef::BLANK
};

fn cx(g: &mut RulesGame) -> Cx<'_> {
    Cx { g, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

/// Your main phase, with a walker of yours that has `loyalty` counters and `adding` of the creatures that add [+1], controlled by
/// `whose`.
fn board(loyalty: i32, adding: usize, whose: PlayerId) -> (RulesGame, ObjectId) {
    let cards: &'static CardTable = Box::leak(Box::new(CardTable::new([&WALKER, &ADDS_ONE])));
    let mut g = RulesGame::new(cards, &crate::Setup { decks: vec![vec![cards.id_of(&WALKER); 20]; 2], ..Default::default() });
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
    let walker = g.state.push_obj(Obj::new(cards.id_of(&WALKER), YOU, Zone::BATTLEFIELD));
    g.state.zone_push(Zone::BATTLEFIELD, walker);
    crate::counters::put(&mut cx(&mut g), walker, CounterKind::Loyalty, loyalty, YOU, crate::counters::How::Effect);
    for _ in 0..adding {
        let id = g.state.push_obj(Obj::new(cards.id_of(&ADDS_ONE), whose, Zone::BATTLEFIELD));
        g.state.zone_push(Zone::BATTLEFIELD, id);
    }
    g.state.see_statics();
    (g, walker)
}

/// Activates the walker's `index`th ability, with `x` as its X: the most X may be, and the loyalty the walker has once the
/// activation is over, whether it is on the stack or was taken back.
fn activated(g: &mut RulesGame, walker: ObjectId, index: u8, x: u32) -> (Option<u32>, bool, i32) {
    g.run();
    let r = g.pending().cloned().expect("priority");
    let RequestKind::Priority { options } = &r.kind else { panic!("not priority: {:?}", r.kind) };
    let option = options.iter().find(|o| o.source == Some(walker) && o.index == index).expect("every loyalty ability that may begin is offered").clone();
    g.answer(r.id, r.player, Answer::Act(Action::of(&option))).expect("a legal answer");
    g.run();
    let mut most_x = None;
    let r = g.pending().cloned().expect("a question");
    if let RequestKind::PayCosts { announcing: true, loyalty: true, most, .. } = r.kind {
        most_x = Some(most);
        g.answer(r.id, r.player, Answer::Announce(x)).expect("a legal X");
        g.run();
    }
    (most_x, !g.state.stack.is_empty(), g.state.obj(walker).counters(CounterKind::Loyalty))
}

/// CR 606.5: [+1] is [+2], [0] is [+1], and [-3] is [-2], paid by a planeswalker with two loyalty counters, which could not pay
/// [-3]; two of them add [+2]. Another player's adds nothing to yours.
#[test]
fn what_is_added_and_the_abilitys_own_cost_are_one_cost() {
    for (index, adding, whose, from, to) in [
        (PLUS, 0, YOU, 2, Some(3)),
        (PLUS, 1, YOU, 2, Some(4)),
        (ZERO, 1, YOU, 2, Some(3)),
        (MINUS_THREE, 0, YOU, 2, None),
        (MINUS_THREE, 1, YOU, 2, Some(0)),
        (MINUS_THREE, 1, YOU, 1, None),
        (MINUS_THREE, 2, YOU, 1, Some(0)),
        (MINUS_THREE, 3, YOU, 1, Some(1)),
        (MINUS_THREE, 4, YOU, 1, Some(2)),
        (MINUS_THREE, 1, THEM, 2, None),
        (PLUS, 2, THEM, 2, Some(3)),
    ] {
        let (mut g, walker) = board(from, adding, whose);
        let looks = looks_payable(&Advice::new(&g), YOU, &ActionOption::on(ActionKind::ActivateAbility, walker, index));
        assert_eq!(looks, to.is_some(), "ability {index} at {from} loyalty with {adding}: it looks as payable as it is");
        let (_, on_the_stack, loyalty) = activated(&mut g, walker, index, 0);
        assert_eq!((on_the_stack, loyalty), (to.is_some(), to.unwrap_or(from)), "ability {index} at {from} loyalty with {adding} of {whose:?}");
        let moves = g.log.iter().filter(|r| matches!(r.event, Event::CountersPut { .. } | Event::CountersRemoved { .. })).count();
        let changed = usize::from(to.is_some_and(|to| to != from));
        assert_eq!(moves, 1 + changed, "the counters move once, the total");
    }
}

/// CR 606.5, 107.3a, 118.3: [-X] with an additional [+1]: X may be one more than the loyalty there is, X = 0 puts one on, and the
/// ability's X is what was announced.
#[test]
fn an_x_reaches_as_far_as_its_total_can_be_paid() {
    for (adding, x, most, to) in [(0, 2, 2, 0), (1, 3, 3, 0), (1, 1, 3, 2), (1, 0, 3, 3), (2, 0, 4, 4)] {
        let (mut g, walker) = board(2, adding, YOU);
        assert_eq!(activated(&mut g, walker, MINUS_X, x), (Some(most), true, to), "X = {x} with {adding}");
        assert_eq!(g.state.stack.last().expect("the ability").x, x);
    }
}

/// The menu row's costs say the change (`OptionCosts::loyalty`), 0 where nothing makes one.
#[test]
fn the_option_says_what_is_added() {
    for (adding, whose, added) in [(0, YOU, 0), (2, YOU, 2), (1, THEM, 0)] {
        let (g, walker) = board(2, adding, whose);
        assert_eq!(option_costs(&Advice::new(&g), YOU, &ActionOption::on(ActionKind::ActivateAbility, walker, PLUS)).loyalty, added);
    }
}
