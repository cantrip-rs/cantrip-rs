//! An X the text of an activated ability defines (CR 107.3c), over a test card with no targets ("{X}, {T}: ... X is the
//! number of cards in your hand", as Bargaining Table's "in an opponent's hand"): its controller announces no X; X is read
//! as the total cost is determined (CR 601.2f by way of 602.2b) and is the ability's X on the stack; and the ability is
//! offered only where the cost at that X could be paid. Reflecting Mirror's scenarios show one that reads its target. And an X
//! that counts its targets ("up to X target lands, where X is the number of page counters on this", Rumbling Crescendo's),
//! read as they are chosen (CR 601.2c by way of 602.2b), before its cost takes what it reads (CR 601.2h).

use crate::actions::payable_options;
use crate::{Cx, Game, Setup};
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);

fn nothing(_: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> {
    Ok(())
}

static FILLER: CardDef = CardDef { name: "Defined X Filler", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

/// "X is the number of cards in your hand."
fn cards_in_your_hand(q: &dyn Query, asker: &Asker, _: &[Target]) -> u32 {
    cantrip_state::count_u32(q.state().zone(Zone::hand(asker.controller)).len())
}

/// "{X}, {T}: Nothing. X is the number of cards in your hand."
static TABLE: CardDef = CardDef {
    name: "Defined X Table",
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[ability(of_mana(mana("{X}")).and(TAP), nothing, "{X}, {T}: Nothing. X is the number of cards in your hand.").x_is(cards_in_your_hand)],
    ..CardDef::BLANK
};

/// "An opponent."
fn an_opponent(_: &dyn Query, asker: &Asker, player: PlayerId) -> bool {
    player != asker.controller
}

/// "The number of cards in that player's hand."
fn cards_in_their_hand(q: &dyn Query, _: &Asker, player: PlayerId) -> u32 {
    cantrip_state::count_u32(q.state().zone(Zone::hand(player)).len())
}

/// "{X}, {T}: Nothing. X is the number of cards in an opponent's hand", as Bargaining Table's.
static BARGAIN: CardDef = CardDef {
    name: "Defined X Bargain",
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[ability(of_mana(mana("{X}")).and(TAP), nothing, "{X}, {T}: Nothing. X is the number of cards in an opponent's hand.")
        .x_is_of_a_player(an_opponent, cards_in_their_hand)],
    ..CardDef::BLANK
};

/// "This ability costs {1} less to activate" (CR 601.2f by way of 602.2b): its own cost change.
fn one_less(_: &dyn Query, _: &Asker, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::less(1)
}

/// "{X}{W/P}, {T}: Nothing. X is the number of cards in your hand. This ability costs {1} less to activate." An X the text
/// defines beside a Phyrexian symbol announced as the ability is proposed (CR 107.4f, 601.2b) and its own cost change.
static TOLL: CardDef = CardDef {
    name: "Defined X Toll",
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[ability(
        of_mana(mana("{X}{W/P}")).and(TAP),
        nothing,
        "{X}{W/P}, {T}: Nothing. X is the number of cards in your hand. This ability costs {1} less to activate.",
    )
    .x_is(cards_in_your_hand)
    .cost_change(one_less)],
    ..CardDef::BLANK
};

/// "The number of page counters on this artifact."
fn pages(q: &dyn Query, asker: &Asker) -> u32 {
    q.obj(asker.source).counters(CounterKind::Page).max(0) as u32
}

fn a_land(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if q.obj(id).zone.is(ZoneKind::Battlefield) && q.chars(id).is(CardType::Land))
}

fn destroy_each(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    cantrip_mechanics::effects::destroy_each_target(g, item)
}

/// "Sacrifice this artifact: Destroy up to X target lands, where X is the number of page counters on this artifact."
static LEDGER: CardDef = CardDef {
    name: "Defined X Ledger",
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[ability(
        SACRIFICE_THIS,
        destroy_each,
        "Sacrifice this artifact: Destroy up to X target lands, where X is the number of page counters on this artifact.",
    )
    .targets(&[target(a_land).between(0, TargetSpec::COUNTED)])
    .counted_by(pages)],
    ..CardDef::BLANK
};

/// Your precombat main phase with priority, nothing anywhere.
fn game() -> Game {
    game_of(2)
}

/// `game` with `players` players.
fn game_of(players: usize) -> Game {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, &TABLE, &TOLL, &LEDGER, &BARGAIN])));
    let deck = || vec![table.id_of(&FILLER); 20];
    let mut g = Game::new(table, &Setup { decks: (0..players).map(|_| deck()).collect(), ..Default::default() });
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

fn put(g: &mut Game, def: &'static CardDef, zone: Zone) -> ObjectId {
    let id = g.state.push_obj(Obj::new(g.cards.id_of(def), YOU, zone));
    g.state.zone_push(zone, id);
    id
}

fn add_mana(g: &mut Game, pool: &[Mana]) {
    let source = g.state.battlefield().first().copied().unwrap_or(ObjectId(0));
    for &m in pool {
        g.state.add_mana(YOU, m, 1, source, None, ManaLasts::Step, false);
    }
}

fn offered(g: &mut Game, source: ObjectId) -> bool {
    let mut cx = Cx { g, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
    payable_options(&mut cx, YOU).iter().any(|o| o.source == Some(source))
}

fn next(g: &mut Game) -> Request {
    g.run();
    g.pending().cloned().expect("a question")
}

#[test]
fn an_x_the_text_defines_is_not_announced_and_is_what_the_cost_is_paid_with() {
    let mut g = game();
    let table = put(&mut g, &TABLE, Zone::BATTLEFIELD);
    // Your hand holds whatever the game dealt; three more make sure X is not 0.
    for _ in 0..3 {
        put(&mut g, &FILLER, Zone::hand(YOU));
    }
    let hand = cantrip_state::count_u32(g.state.zone(Zone::hand(YOU)).len());
    add_mana(&mut g, &vec![Mana::C; hand as usize - 1]);
    assert!(!offered(&mut g, table), "one mana short of the cards in your hand");
    add_mana(&mut g, &[Mana::C, Mana::C]);
    assert!(offered(&mut g, table), "enough for the cards in your hand");

    let r = next(&mut g);
    let RequestKind::Priority { options } = &r.kind else { panic!("expected priority, got {:?}", r.kind) };
    let option = options.iter().find(|o| o.source == Some(table)).expect("it is offered").clone();
    g.answer(r.id, r.player, Answer::Act(Action::of(&option))).expect("a legal answer");
    let r = next(&mut g);
    assert!(!matches!(r.kind, RequestKind::PayCosts { announcing: true, .. }), "X is not announced (CR 107.3c), got {:?}", r.kind);
    if let RequestKind::PayCosts { options, .. } = &r.kind {
        let confirm = options.iter().find(|o| o.kind == ActionKind::ConfirmCasting).expect("the pool pays it").clone();
        g.answer(r.id, r.player, Answer::Act(Action::of(&confirm))).expect("a legal answer");
        next(&mut g);
    }
    assert_eq!(g.state.stack.last().map(|i| (i.object, i.x)), Some((table, hand)), "X is the cards in your hand");
    assert_eq!(g.state.player(YOU).pool.total(), 1, "{{X}} paid as that many, one mana left");
}

#[test]
fn an_x_the_text_defines_composes_with_a_phyrexian_symbol_paid_with_life_and_the_abilitys_own_cost_change() {
    let mut g = game();
    let toll = put(&mut g, &TOLL, Zone::BATTLEFIELD);
    for _ in 0..3 {
        put(&mut g, &FILLER, Zone::hand(YOU));
    }
    let hand = cantrip_state::count_u32(g.state.zone(Zone::hand(YOU)).len());
    // No white mana: {W/P} is paid with 2 life, and the total is X ({hand}) less {1}.
    add_mana(&mut g, &vec![Mana::C; hand as usize - 2]);
    assert!(!offered(&mut g, toll), "one mana short of X less {{1}}");
    add_mana(&mut g, &[Mana::C]);
    assert!(offered(&mut g, toll), "X less {{1}}, the Phyrexian symbol paid with life");

    let r = next(&mut g);
    let RequestKind::Priority { options } = &r.kind else { panic!("expected priority, got {:?}", r.kind) };
    let option = options.iter().find(|o| o.source == Some(toll)).expect("it is offered").clone();
    g.answer(r.id, r.player, Answer::Act(Action::of(&option))).expect("a legal answer");
    loop {
        let r = next(&mut g);
        match &r.kind {
            RequestKind::PayCosts { announcing: true, .. } => panic!("X is not announced (CR 107.3c)"),
            RequestKind::PayCosts { options, .. } => {
                let confirm = options.iter().find(|o| o.kind == ActionKind::ConfirmCasting).expect("the pool and life pay it").clone();
                g.answer(r.id, r.player, Answer::Act(Action::of(&confirm))).expect("a legal answer");
            }
            // How {W/P} is paid, announced as the ability is proposed (CR 601.2b): with 2 life.
            RequestKind::ChooseModes { .. } => g.answer(r.id, r.player, Answer::Modes(vec![0])).expect("paying life"),
            RequestKind::Priority { .. } => break,
            other => panic!("unexpected question {other:?}"),
        }
    }
    assert_eq!(g.state.stack.last().map(|i| (i.object, i.x)), Some((toll, hand)), "X is the cards in your hand");
    assert_eq!(g.state.player(YOU).pool.total(), 0, "X less {{1}} paid with mana");
    assert_eq!(g.state.player(YOU).life, 18, "{{W/P}} paid with 2 life");
}

/// The Bargain in a game of three players whose hands have three cards (you), two more than `few` and `few`, with `mana` in your pool.
fn bargain(mana: u32, few: u32) -> (Game, ObjectId) {
    let mut g = game_of(3);
    for (player, cards) in [(YOU, 3), (PlayerId(1), few + 2), (PlayerId(2), few)] {
        let hand = Zone::hand(player);
        for id in g.state.zone(hand).to_vec() {
            g.state.zone_remove(hand, id);
        }
        for _ in 0..cards {
            let id = g.state.push_obj(Obj::new(g.cards.id_of(&FILLER), player, hand));
            g.state.zone_push(hand, id);
        }
    }
    let source = put(&mut g, &BARGAIN, Zone::BATTLEFIELD);
    add_mana(&mut g, &vec![Mana::C; mana as usize]);
    (g, source)
}

/// Activates `source`'s ability and answers its payment; the players it asked to choose among, if it asked, with `choice` taken.
fn activate_bargain(g: &mut Game, source: ObjectId, choice: PlayerId) -> Option<Vec<PlayerId>> {
    let r = next(g);
    let RequestKind::Priority { options } = &r.kind else { panic!("expected priority, got {:?}", r.kind) };
    let option = options.iter().find(|o| o.source == Some(source)).expect("it is offered").clone();
    g.answer(r.id, r.player, Answer::Act(Action::of(&option))).expect("a legal answer");
    let mut asked = None;
    loop {
        let r = next(g);
        match &r.kind {
            RequestKind::PayCosts { announcing: true, .. } => panic!("X is not announced (CR 107.3c)"),
            RequestKind::ChoosePlayer { candidates, .. } => {
                asked = Some(candidates.clone());
                g.answer(r.id, r.player, Answer::Player(choice)).expect("one of them");
            }
            RequestKind::PayCosts { options, .. } => {
                let confirm = options.iter().find(|o| o.kind == ActionKind::ConfirmCasting).expect("the pool pays it").clone();
                g.answer(r.id, r.player, Answer::Act(Action::of(&confirm))).expect("a legal answer");
            }
            RequestKind::Priority { .. } => return asked,
            other => panic!("unexpected question {other:?}"),
        }
    }
}

#[test]
fn an_x_read_of_an_opponent_is_that_of_the_one_chosen_as_the_ability_is_activated() {
    let (few, many) = (PlayerId(2), PlayerId(1));
    for (choice, x) in [(few, 2), (many, 4)] {
        let (mut g, source) = bargain(4, 2);
        let mut asked = activate_bargain(&mut g, source, choice).expect("two opponents X can be read of");
        asked.sort_unstable();
        assert_eq!(asked, [many, few], "each opponent, not you");
        let item = g.state.stack.last().expect("on the stack");
        assert_eq!((item.object, item.x, item.target_count), (source, x, 0), "X is the cards in that hand, and no one is a target");
        assert_eq!(g.state.player(YOU).pool.total(), 4 - x, "paid as that many");
    }
}

#[test]
fn an_x_read_of_an_opponent_is_judged_by_the_least_that_can_be_chosen() {
    let (mut g, source) = bargain(1, 2);
    assert!(!offered(&mut g, source), "one mana for hands of four and two");
    add_mana(&mut g, &[Mana::C]);
    assert!(offered(&mut g, source), "two mana pays for the hand of two");
    let asked = activate_bargain(&mut g, source, PlayerId(2)).expect("the hand of four may be chosen too: its payment finds it can't be paid");
    assert_eq!(asked.len(), 2);
    assert_eq!(g.state.stack.last().map(|i| (i.object, i.x)), Some((source, 2)));
    assert_eq!(g.state.player(YOU).pool.total(), 0);
}

#[test]
fn an_x_read_of_an_empty_hand_is_nothing() {
    let (mut g, source) = bargain(0, 0);
    assert!(offered(&mut g, source), "nothing to pay for an empty hand");
    activate_bargain(&mut g, source, PlayerId(2)).expect("both opponents");
    assert_eq!(g.state.stack.last().map(|i| (i.object, i.x)), Some((source, 0)));
}

/// The Ledger with `counters` page counters and three lands on the battlefield, its ability just activated.
fn ledger_activated(counters: i32) -> (Game, ObjectId, [ObjectId; 3], Request) {
    let mut g = game();
    let ledger = put(&mut g, &LEDGER, Zone::BATTLEFIELD);
    let lands = [(); 3].map(|()| put(&mut g, &FILLER, Zone::BATTLEFIELD));
    if counters > 0 {
        let mut cx = Cx { g: &mut g, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        crate::counters::put(&mut cx, ledger, CounterKind::Page, counters, YOU, crate::counters::How::Effect);
    }
    let r = next(&mut g);
    let RequestKind::Priority { options } = &r.kind else { panic!("expected priority, got {:?}", r.kind) };
    let option = options.iter().find(|o| o.source == Some(ledger)).expect("it is offered").clone();
    g.answer(r.id, r.player, Answer::Act(Action::of(&option))).expect("a legal answer");
    let r = next(&mut g);
    (g, ledger, lands, r)
}

#[test]
fn up_to_x_targets_reads_the_x_its_text_defines_before_the_source_is_sacrificed() {
    let (mut g, ledger, lands, r) = ledger_activated(2);
    let RequestKind::ChooseTarget { candidates, least, count, .. } = &r.kind else { panic!("its targets are asked: {:?}", r.kind) };
    assert_eq!((candidates.len(), *least, *count), (3, 0, 2), "up to two of the three lands (CR 601.2c)");
    assert!(g.state.battlefield().contains(&ledger), "the sacrifice is paid once the targets are chosen (CR 601.2h)");
    assert!(g.answer(r.id, r.player, Answer::Targets(lands.map(Target::Object).to_vec())).is_err(), "not all three");
    g.answer(r.id, r.player, Answer::Targets(vec![Target::Object(lands[0]), Target::Object(lands[2])])).expect("two of them");
    let mut r = next(&mut g);
    assert!(!g.state.battlefield().contains(&ledger));
    assert_eq!(g.state.stack.last().map(|i| (i.counted, i.x, i.target_count)), Some((2, 0, 2)), "a count, and no X announced (CR 107.3c)");
    while !g.state.stack.is_empty() {
        g.answer(r.id, r.player, Answer::Pass).expect("priority");
        r = next(&mut g);
    }
    assert_eq!(lands.map(|id| g.state.battlefield().contains(&id)), [false, true, false]);
}

#[test]
fn an_x_of_nothing_asks_for_no_target_and_the_ability_is_still_activated() {
    let (g, ledger, _, r) = ledger_activated(0);
    assert!(matches!(r.kind, RequestKind::Priority { .. }), "no target to choose, got {:?}", r.kind);
    assert!(!g.state.battlefield().contains(&ledger));
    assert_eq!(g.state.stack.last().map(|i| i.target_count), Some(0));
}
