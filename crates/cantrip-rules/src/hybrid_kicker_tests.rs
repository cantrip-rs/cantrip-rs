//! Every symbol of an additional cost is part of the total (CR 601.2f: "the mana cost or alternative cost ..., plus all
//! additional costs and cost increases"), over test cards: a multikicker {W/U} (Zethi, Arcane Blademaster's, CR 702.33c)
//! kicked 0, 1, 2, 6, 7 and 300 times costs its mana cost and that many hybrid symbols - seven past the six a cost once
//! held, three hundred past a byte -
//! each paid with either color (CR 107.4e), and is not cast one mana short; a kicker with a Phyrexian symbol, and one with a
//! hybrid Phyrexian symbol, is paid with mana or 2 life (CR 107.4f, 601.2b); a splice cost with a hybrid symbol (CR 702.47a)
//! is paid with the spell. No printed card is added here.

use crate::{Game, Setup};
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);

static LAND: CardDef = CardDef { name: "Hybrid Kicker Test Land", types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

fn nothing(_: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> {
    Ok(())
}

/// A sorcery for {1}{W}{U} with multikicker {W/U}: Zethi's costs.
static MULTIKICKED: CardDef = CardDef {
    name: "Hybrid Kicker Test Multikicked",
    cost: mana("{1}{W}{U}"),
    has_cost: true,
    types: TypeSet::of(&[CardType::Sorcery]),
    spell: spell(&[], nothing),
    kicker: multikicker(mana("{W/U}")),
    ..CardDef::BLANK
};

/// A sorcery for {1} with kicker {W/P}.
static PHYREXIAN_KICKED: CardDef = CardDef { name: "Hybrid Kicker Test Phyrexian", cost: mana("{1}"), kicker: kicker(mana("{W/P}")), ..MULTIKICKED };

/// A sorcery for {1} with kicker {G/U/P}.
static HYBRID_PHYREXIAN_KICKED: CardDef = CardDef { name: "Hybrid Kicker Test Hybrid Phyrexian", cost: mana("{1}"), kicker: kicker(mana("{G/U/P}")), ..MULTIKICKED };

/// An Arcane sorcery for {1}.
static ARCANE: CardDef = CardDef {
    name: "Hybrid Kicker Test Arcane",
    cost: mana("{1}"),
    has_cost: true,
    types: TypeSet::of(&[CardType::Sorcery]),
    subtypes: SubtypeSet::of(&[Subtype::Arcane]),
    spell: spell(&[], nothing),
    ..CardDef::BLANK
};

/// An instant with "Splice onto Arcane {W/U}".
static SPLICER: CardDef = CardDef {
    name: "Hybrid Kicker Test Splicer",
    cost: mana("{2}"),
    has_cost: true,
    types: TypeSet::of(&[CardType::Instant]),
    spell: spell(&[], nothing),
    splice: Some(Splice::onto_arcane(cost("{W/U}"))),
    ..CardDef::BLANK
};

/// Your main phase with priority, an empty stack, and `card` in your hand.
fn game(card: &'static CardDef) -> (Game, ObjectId) {
    let defs: Vec<&'static CardDef> = vec![&LAND, &MULTIKICKED, &PHYREXIAN_KICKED, &HYBRID_PHYREXIAN_KICKED, &ARCANE, &SPLICER];
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new(defs)));
    let deck = || vec![table.id_of(&LAND); 20];
    let mut g = Game::new(table, &Setup { decks: vec![deck(), deck()], ..Default::default() });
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
    let id = put(&mut g, card);
    (g, id)
}

fn put(g: &mut Game, def: &'static CardDef) -> ObjectId {
    let id = g.state.push_obj(Obj::new(g.cards.id_of(def), YOU, Zone::hand(YOU)));
    g.state.zone_push(Zone::hand(YOU), id);
    id
}

/// Each of `mana` added to your pool.
fn pool(g: &mut Game, mana: &[(Mana, u32)]) {
    for &(m, n) in mana {
        g.state.add_mana(YOU, m, n, ObjectId::NONE, None, ManaLasts::Step, false);
    }
}

/// How a cast is answered: the kicks announced, the cards spliced, and the Phyrexian symbols paid with life.
#[derive(Default)]
struct Answers {
    kicks: u32,
    splice: Vec<ObjectId>,
    life: Vec<u8>,
}

/// Casts `card` as `answers` says, paying from the pool: whether it was cast (it is on the stack) or taken back, the payment
/// unable to go on.
fn cast(g: &mut Game, card: ObjectId, answers: &Answers) -> bool {
    g.run();
    let r = g.pending().cloned().expect("priority");
    let RequestKind::Priority { options } = &r.kind else { panic!("priority first, got {:?}", r.kind) };
    let o = options.iter().find(|o| o.kind == ActionKind::CastSpell && o.source == Some(card)).expect("the cast is offered").clone();
    g.answer(r.id, r.player, Answer::Act(Action::of(&o))).expect("the cast");
    loop {
        g.run();
        let r = g.pending().cloned().expect("a question");
        let answer = match &r.kind {
            RequestKind::PayCosts { announcing: true, .. } => Answer::Announce(answers.kicks),
            RequestKind::ChooseCards { purpose: Purpose::Splice, .. } => Answer::Cards(answers.splice.clone()),
            RequestKind::ChooseModes { modes, .. } if modes.iter().all(|m| matches!(m, Label::PayLife(_) | Label::PayLifeHybrid(..))) => Answer::Modes(answers.life.clone()),
            RequestKind::ChooseModes { .. } => Answer::Modes(Vec::new()),
            RequestKind::ChooseCostPayment { choices, .. } => Answer::CostPayment(choices.iter().position(|c| c.kind == CostPaymentKind::Mana).unwrap_or(0)),
            RequestKind::PayCosts { options, .. } => {
                let pay = options
                    .iter()
                    .find(|o| o.kind == ActionKind::ConfirmCasting)
                    .or_else(|| options.iter().find(|o| o.kind == ActionKind::AssignMana))
                    .or_else(|| options.iter().find(|o| o.kind == ActionKind::CancelCasting))
                    .expect("the payment goes on or is given up");
                Answer::Act(Action::of(pay))
            }
            RequestKind::Priority { .. } => break,
            other => panic!("unexpected {other:?}"),
        };
        g.answer(r.id, r.player, answer).expect("a legal answer");
    }
    g.state.stack.last().is_some_and(|item| item.object != card && g.state.obj(item.object).card == g.state.obj(card).card)
}

fn pool_left(g: &Game) -> u32 {
    g.state.player(YOU).pool.total()
}

/// CR 601.2f, 702.33c, 107.4e: a multikicker {W/U} kicked `n` times costs {1}{W}{U} and `n` {W/U}, each paid with white or
/// blue: kicked 0, 1, 2, 6 and 7 times - seven past the six hybrid symbols a cost once held - the cast takes exactly that
/// much, all white, all blue or both, and one mana short it is not cast. Kicked 300 times, past what a byte counts, too.
#[test]
fn a_hybrid_multikicker_costs_one_hybrid_symbol_for_each_kick() {
    for n in [0, 1, 2, 6, 7] {
        for (white, blue) in [(n, 0), (0, n), (n / 2, n - n / 2)] {
            let (mut g, card) = game(&MULTIKICKED);
            pool(&mut g, &[(Mana::C, 1), (Mana::W, 1 + white), (Mana::U, 1 + blue)]);
            assert!(cast(&mut g, card, &Answers { kicks: n, ..Answers::default() }), "kicked {n} times with {white} white and {blue} blue");
            assert_eq!(g.state.stack.last().map(|i| i.kicked), Some(n));
            assert_eq!(pool_left(&g), 0, "kicked {n} times, the whole pool pays it");
        }
        if n > 0 {
            // One mana short of the kicks announced: the cast is taken back, the mana kept.
            let (mut g, card) = game(&MULTIKICKED);
            pool(&mut g, &[(Mana::C, 1), (Mana::W, n), (Mana::U, 1)]);
            assert!(!cast(&mut g, card, &Answers { kicks: n, ..Answers::default() }), "kicked {n} times one mana short");
            assert!(g.state.zone(Zone::hand(YOU)).contains(&card) && g.state.stack.is_empty());
            assert_eq!(pool_left(&g), n + 2);
            // Nor with a mana that is neither half.
            let (mut g, card) = game(&MULTIKICKED);
            pool(&mut g, &[(Mana::C, 1), (Mana::W, n), (Mana::U, 1), (Mana::R, 1)]);
            assert!(!cast(&mut g, card, &Answers { kicks: n, ..Answers::default() }), "red pays no {{W/U}}");
        }
    }
    // Kicked 300 times, past what a byte counts: 300 hybrid symbols, paid half white and half blue, and one short not cast.
    let (mut g, card) = game(&MULTIKICKED);
    pool(&mut g, &[(Mana::C, 1), (Mana::W, 151), (Mana::U, 151)]);
    assert!(cast(&mut g, card, &Answers { kicks: 300, ..Answers::default() }), "kicked 300 times");
    assert_eq!((g.state.stack.last().map(|i| i.kicked), pool_left(&g)), (Some(300), 0));
    let (mut g, card) = game(&MULTIKICKED);
    pool(&mut g, &[(Mana::C, 1), (Mana::W, 151), (Mana::U, 150)]);
    assert!(!cast(&mut g, card, &Answers { kicks: 300, ..Answers::default() }), "kicked 300 times one mana short");
}

/// CR 601.2f, 107.4f, 601.2b: a kicker {W/P} is paid with {W} or 2 life, announced as the cost is; with neither it is not.
#[test]
fn a_phyrexian_kicker_is_paid_with_its_color_or_two_life() {
    // With mana.
    let (mut g, card) = game(&PHYREXIAN_KICKED);
    pool(&mut g, &[(Mana::C, 1), (Mana::W, 1)]);
    let life = g.state.player(YOU).life;
    assert!(cast(&mut g, card, &Answers { kicks: 1, ..Answers::default() }));
    assert_eq!((pool_left(&g), g.state.player(YOU).life), (0, life));
    assert_eq!(g.state.stack.last().map(|i| i.kicked), Some(1));
    // With 2 life.
    let (mut g, card) = game(&PHYREXIAN_KICKED);
    pool(&mut g, &[(Mana::C, 1)]);
    assert!(cast(&mut g, card, &Answers { kicks: 1, life: vec![0], ..Answers::default() }));
    assert_eq!((pool_left(&g), g.state.player(YOU).life), (0, life - 2));
    // Neither: {W/P} announced as mana with no white mana to pay it.
    let (mut g, card) = game(&PHYREXIAN_KICKED);
    pool(&mut g, &[(Mana::C, 1), (Mana::U, 1)]);
    assert!(!cast(&mut g, card, &Answers { kicks: 1, ..Answers::default() }));
    assert_eq!((pool_left(&g), g.state.player(YOU).life), (2, life));
}

/// CR 601.2f, 107.4f: a kicker {G/U/P} is paid with {G}, {U} or 2 life.
#[test]
fn a_hybrid_phyrexian_kicker_is_paid_with_either_color_or_two_life() {
    let life = 20;
    for m in [Mana::G, Mana::U] {
        let (mut g, card) = game(&HYBRID_PHYREXIAN_KICKED);
        pool(&mut g, &[(Mana::C, 1), (m, 1)]);
        assert!(cast(&mut g, card, &Answers { kicks: 1, ..Answers::default() }), "paid with {m:?}");
        assert_eq!((pool_left(&g), g.state.player(YOU).life), (0, life));
    }
    let (mut g, card) = game(&HYBRID_PHYREXIAN_KICKED);
    pool(&mut g, &[(Mana::C, 1)]);
    assert!(cast(&mut g, card, &Answers { kicks: 1, life: vec![0], ..Answers::default() }));
    assert_eq!((pool_left(&g), g.state.player(YOU).life), (0, life - 2));
    let (mut g, card) = game(&HYBRID_PHYREXIAN_KICKED);
    pool(&mut g, &[(Mana::C, 1), (Mana::W, 1)]);
    assert!(!cast(&mut g, card, &Answers { kicks: 1, ..Answers::default() }), "white pays no {{G/U/P}}");
}

/// CR 702.47a, 601.2f: a card spliced for {W/U} adds a {W/U} to the spell's total, paid with white or blue; with neither, the
/// spell is not cast spliced.
#[test]
fn a_hybrid_splice_cost_is_paid_with_the_spell() {
    for m in [Mana::W, Mana::U] {
        let (mut g, arcane) = game(&ARCANE);
        let splicer = put(&mut g, &SPLICER);
        pool(&mut g, &[(Mana::C, 1), (m, 1)]);
        assert!(cast(&mut g, arcane, &Answers { splice: vec![splicer], ..Answers::default() }), "spliced, paid with {m:?}");
        assert_eq!(pool_left(&g), 0);
    }
    let (mut g, arcane) = game(&ARCANE);
    let splicer = put(&mut g, &SPLICER);
    pool(&mut g, &[(Mana::C, 2)]);
    assert!(!cast(&mut g, arcane, &Answers { splice: vec![splicer], ..Answers::default() }), "colorless pays no {{W/U}}");
    assert_eq!(pool_left(&g), 2);
}
