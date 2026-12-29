//! A spell that has an X and a kicker with no {X} of its own announces both (CR 601.2b), the kicks and then X, and its total
//! cost has both (CR 601.2f); and an alternative cost whose X measures what it takes ("exile a card with mana value X from your
//! hand rather than pay this spell's mana cost", CR 118.9) announces that X (CR 107.3a), while a spell cast without paying its
//! mana cost has X 0 (CR 107.3b). Over test cards: no printed card is added here.

use crate::advice::{most_affordable_x, Advice};
use crate::{Game, Setup};
use cantrip_api::pay::{chosen, Act, Does, PayRule, Take, Zones};
use cantrip_api::select::part;
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

fn nothing(_: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> {
    Ok(())
}

static LAND: CardDef = CardDef { name: "X And Kicks Test Land", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

/// {X}{R}, kicker {2}.
static KICKED: CardDef = CardDef {
    name: "X And Kicks Test Kicked",
    cost: mana("{X}{R}"),
    has_cost: true,
    types: TypeSet::of(&[CardType::Sorcery]),
    kicker: kicker(mana("{2}")),
    spell: spell(&[], nothing),
    ..CardDef::BLANK
};

/// {X}{R}, multikicker {1}.
static MULTIKICKED: CardDef = CardDef { name: "X And Kicks Test Multikicked", kicker: multikicker(mana("{1}")), ..KICKED };

/// {X}{R}, kicker {2} and/or {B}.
static AND_OR: CardDef = CardDef {
    name: "X And Kicks Test And/Or",
    optional_cost: Some(OptionalCost { kicker: true, ..OptionalCost::new(cost("{B}")) }),
    labels: &["Not with {B}", "With {B}"],
    ..KICKED
};

/// {R}, kicker {X}{2}.
static KICKED_WITH_X: CardDef = CardDef { name: "X And Kicks Test Kicker X", cost: mana("{R}"), kicker: kicker(mana("{X}{2}")), ..KICKED };

/// {R}, kicker {X}, X can't be 0: one announcement, X.
static KICKED_WITH_SOME_X: CardDef =
    CardDef { name: "X And Kicks Test Kicker Some X", kicker: kicker(mana("{X}")), x_cant_be_zero: true, ..KICKED_WITH_X };

/// {X}{R}, kicker {X}{2}.
static KICKED_WITH_THE_SAME_X: CardDef = CardDef { name: "X And Kicks Test Same X", cost: mana("{X}{R}"), ..KICKED_WITH_X };

/// {X}{R}, kicker {2}, "Spend only black mana on X."
static BLACK_X: CardDef = CardDef { name: "X And Kicks Test Black X", x_mana: XMana::only(Mana::B), ..KICKED };

/// "Exile a card with mana value X from your hand."
static EXILE_OF_X: PayRule = PayRule {
    does: Does::new(Act::Remove, Zones::HAND, Zones::EXILE),
    takes: |q, p| Take { from: p.hand(q), rule: p.exactly(1).with(part(&(mana_value_is as SelectFn), p.n, "with mana value {n}")), slots: Vec::new() },
    pay: chosen::EXILE_FROM_HAND.pay,
    words: |_, p| format!("Exile a card with mana value {} from your hand", p.n),
    governs: "the mana value of the card you exile",
    most: Some(|q, _, eligible| eligible.iter().map(|&id| q.mana_value(id)).max()),
    ..PayRule::NOTHING
};

fn mana_value_is(q: &dyn Query, choice: &Choice, exactly: u32) -> Verdict {
    Verdict::each(choice, |card| q.mana_value(card) == exactly)
}

fn any(_: &dyn Query, _: &Asker, _: ObjectId) -> bool {
    true
}

/// {X}{R}, or exile a card with mana value X from your hand.
static SHOAL: CardDef = CardDef {
    name: "X And Kicks Test Shoal",
    ways: &[way(measured(&EXILE_OF_X, any), ZoneKind::Hand, "Exile a card with mana value X from your hand")],
    kicker: None,
    ..KICKED
};

/// {X}{R}, or {R} and discard X cards.
static DISCARDS_X: CardDef = CardDef {
    name: "X And Kicks Test Discards X",
    ways: &[way(cost("{R}").and(discard_x_cards()), ZoneKind::Hand, "{R}, Discard X cards")],
    kicker: None,
    ..KICKED
};

static TWO: CardDef = CardDef { name: "X And Kicks Test Two", cost: mana("{2}"), kicker: None, ..KICKED };
static FOUR: CardDef = CardDef { name: "X And Kicks Test Four", cost: mana("{4}"), ..TWO };

/// "Spells with mana value 4 or less can't be cast", "... 5 or less ...".
static BAN_FOUR: CardDef = CardDef { name: "X And Kicks Test Ban Four", types: TypeSet::of(&[CardType::Artifact]), spell_rules: &[five_or_more], ..CardDef::BLANK };
static BAN_FIVE: CardDef = CardDef { name: "X And Kicks Test Ban Five", spell_rules: &[six_or_more], ..BAN_FOUR };

fn five_or_more(q: &dyn Query, _: &Asker, _: PlayerId, spell: ObjectId) -> bool {
    q.mana_value(spell) >= 5
}

fn six_or_more(q: &dyn Query, _: &Asker, _: PlayerId, spell: ObjectId) -> bool {
    q.mana_value(spell) >= 6
}

/// Your precombat main phase with priority, `card` the only card in your hand, and these mana in your pool.
fn game(card: &'static CardDef, pool: &[(Mana, u32)]) -> (Game, ObjectId) {
    let table: &'static CardTable =
        Box::leak(Box::new(CardTable::new([&LAND, &KICKED, &MULTIKICKED, &AND_OR, &KICKED_WITH_X, &KICKED_WITH_SOME_X, &KICKED_WITH_THE_SAME_X, &BLACK_X, &SHOAL, &DISCARDS_X, &TWO, &FOUR, &BAN_FOUR, &BAN_FIVE])));
    let deck = || vec![table.id_of(&LAND); 20];
    let mut g = Game::new(table, &Setup { decks: vec![deck(), deck()], ..Default::default() });
    g.verify = true;
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    for player in [YOU, THEM] {
        for id in g.state.zone(Zone::hand(player)).to_vec() {
            g.state.zone_remove(Zone::hand(player), id);
        }
    }
    g.state.update_turn(|t| {
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    g.state.frame_push(Frame::new(FrameKind::Priority));
    g.state.update_player(YOU, |p| p.turn_began = 1);
    for &(m, n) in pool {
        g.state.add_mana(YOU, m, n, ObjectId::NONE, None, ManaLasts::Step, false);
    }
    let id = put(&mut g, card, YOU, Zone::hand(YOU));
    (g, id)
}

fn put(g: &mut Game, def: &'static CardDef, owner: PlayerId, zone: Zone) -> ObjectId {
    let id = g.state.push_obj(Obj::new(g.cards.id_of(def), owner, zone));
    g.state.zone_push(zone, id);
    g.state.see_statics();
    id
}

/// What a cast came to.
#[derive(Default)]
struct Came {
    /// The announcements asked for, in order: whether each was for an X, and the most the question allows.
    asked: Vec<(bool, u32)>,
    /// The most that could be paid of an X paid in mana, as the host sends it.
    affordable: Option<u32>,
    /// The spell on the stack, or `None` where the cast was taken back or never offered.
    spell: Option<StackItem>,
    /// The mana left in your pool.
    left: u32,
}

/// Casts `card` by its way `index`, announcing `numbers` in the order they are asked for, paying the second kicker if
/// `second`, from the pool.
fn cast(g: &mut Game, card: ObjectId, index: u8, numbers: &[u32], second: bool) -> Came {
    let mut came = Came::default();
    let mut numbers = numbers.iter().copied();
    g.run();
    let r = g.pending().cloned().expect("priority");
    let RequestKind::Priority { options } = &r.kind else { panic!("priority first, got {:?}", r.kind) };
    let Some(o) = options.iter().find(|o| o.kind == ActionKind::CastSpell && o.source == Some(card) && o.index == index) else { return came };
    g.answer(r.id, r.player, Answer::Act(Action::of(o))).expect("the cast");
    loop {
        g.run();
        let r = g.pending().cloned().expect("a question");
        let answer = match &r.kind {
            RequestKind::PayCosts { announcing: true, source, x_cost, least, most, governs, .. } => {
                came.asked.push((x_cost.is_some() || !governs.is_empty(), *most));
                if let Some(x_cost) = x_cost.as_deref() {
                    came.affordable = most_affordable_x(&Advice::new(g), YOU, *source, x_cost, *least, *most);
                }
                Answer::Announce(numbers.next().expect("no more is announced than the test says"))
            }
            RequestKind::ChooseModes { .. } => Answer::Modes(vec![u8::from(second)]),
            RequestKind::ChooseCards { cards, .. } => {
                let some = cards.iter().map(|&card| vec![card]).chain((2..=cards.len()).map(|n| cards[..n].to_vec()));
                let fits = some.map(Answer::Cards).find(|answer| crate::check_answer(g, &r, answer).is_ok());
                fits.expect("cards to exile or discard")
            }
            RequestKind::PayCosts { options, .. } => {
                let pay = [ActionKind::ConfirmCasting, ActionKind::AssignMana, ActionKind::CancelCasting]
                    .iter()
                    .find_map(|&kind| options.iter().find(|o| o.kind == kind))
                    .expect("the payment goes on or is given up");
                Answer::Act(Action::of(pay))
            }
            RequestKind::Priority { .. } => break,
            other => panic!("unexpected {other:?}"),
        };
        g.answer(r.id, r.player, answer).expect("a legal answer");
    }
    assert_eq!(numbers.next(), None, "every number is asked for");
    came.spell = g.state.stack.last().cloned();
    came.left = g.state.player(YOU).pool.total();
    came
}

/// CR 601.2b, 601.2f: {X}{R} with kicker {2} asks for the kick and then for X, and costs both.
#[test]
fn a_kicker_and_an_x_are_both_announced_and_both_paid() {
    for (kicks, x) in [(0, 0), (0, 3), (1, 0), (1, 3), (1, 300)] {
        let total = 1 + 2 * kicks + x;
        let (mut g, card) = game(&KICKED, &[(Mana::R, total)]);
        let came = cast(&mut g, card, 0, &[kicks, x], false);
        assert_eq!(came.asked.iter().map(|a| a.0).collect::<Vec<_>>(), [false, true], "the kick, then X");
        assert_eq!(came.affordable, Some(x), "what is left once the kick is counted");
        let spell = came.spell.expect("the exact mana casts it");
        assert_eq!((spell.kicked, spell.x, spell.counted, came.left), (kicks, x, x, 0));
        // One mana short of what was announced, it is taken back.
        let (mut g, card) = game(&KICKED, &[(Mana::R, total - 1)]);
        if total > 1 {
            let came = cast(&mut g, card, 0, &[kicks, x], false);
            assert!(came.spell.is_none(), "kicked {kicks} with X {x} costs {total}");
            assert_eq!(came.left, total - 1);
        }
    }
}

/// CR 702.33c-d: so does a multikicker, for each of its kicks.
#[test]
fn a_multikicker_and_an_x_are_both_announced_and_both_paid() {
    for (kicks, x) in [(0, 2), (2, 0), (3, 2)] {
        let (mut g, card) = game(&MULTIKICKED, &[(Mana::R, 1 + kicks + x)]);
        let came = cast(&mut g, card, 0, &[kicks, x], false);
        assert_eq!(came.affordable, Some(x));
        let spell = came.spell.expect("the exact mana casts it");
        assert_eq!((spell.kicked, spell.x, came.left), (kicks, x, 0));
    }
}

/// CR 702.33b, 702.33d, 702.33f: of "kicker {2} and/or {B}" either, both or neither is paid beside X, each paid one kicks the
/// spell, and `paid` says whether the second was.
#[test]
fn either_or_both_of_two_kickers_are_paid_beside_an_x() {
    for (first, second) in [(0, false), (1, false), (0, true), (1, true)] {
        let (mut g, card) = game(&AND_OR, &[(Mana::R, 1 + 2 * first + 2), (Mana::B, 1)]);
        let came = cast(&mut g, card, 0, &[first, 2], second);
        let spell = came.spell.expect("it is cast");
        let paid = u32::from(second);
        assert_eq!((spell.kicked, spell.paid, spell.x, came.left), (first + paid, paid, 2, 1 - paid));
    }
}

/// CR 107.3a, 702.33a, 702.33d: "kicker {X}{2}" is announced, and then its X, which may be 0: paying the {2} alone kicks it.
/// Not kicked there is no X to announce, and it costs neither. One mana short of what was announced, it is taken back.
#[test]
fn a_kicker_with_x_is_kicked_with_any_x_and_costs_the_rest_of_it() {
    for (numbers, total) in [(&[0][..], 1), (&[1, 0][..], 3), (&[1, 3][..], 6), (&[1, 300][..], 303)] {
        let (kicks, x) = (numbers[0], numbers.get(1).copied().unwrap_or(0));
        let (mut g, card) = game(&KICKED_WITH_X, &[(Mana::R, total)]);
        let came = cast(&mut g, card, 0, numbers, false);
        assert_eq!(came.asked.iter().map(|a| a.0).collect::<Vec<_>>(), [false, true][..numbers.len()], "the kick, then X");
        assert_eq!(came.asked[0].1, 1, "a kicker is paid once at most");
        assert_eq!(came.affordable, (kicks > 0).then_some(x));
        let spell = came.spell.expect("the exact mana casts it");
        assert_eq!((spell.kicked, spell.x, spell.counted, came.left), (kicks, x, x, 0));
        let obj = g.state.obj(spell.object);
        assert_eq!((obj.kicked, obj.x), (kicks, x));
        if kicks > 0 {
            let (mut g, card) = game(&KICKED_WITH_X, &[(Mana::R, total - 1)]);
            assert!(cast(&mut g, card, 0, numbers, false).spell.is_none(), "{numbers:?} costs {total}");
        }
    }
}

/// CR 107.3a: where the kicker's X can't be 0 the X is the one announcement, 0 not kicking it.
#[test]
fn a_kicker_whose_x_cant_be_zero_is_announced_once() {
    for (x, total) in [(0, 1), (3, 4)] {
        let (mut g, card) = game(&KICKED_WITH_SOME_X, &[(Mana::R, total)]);
        let came = cast(&mut g, card, 0, &[x], false);
        assert_eq!(came.asked.len(), 1);
        let spell = came.spell.expect("it is cast");
        assert_eq!((spell.kicked, spell.x, came.left), (u32::from(x > 0), x, 0));
    }
}

/// CR 107.3a: one X is announced for all the {X}s of the costs paid, the mana cost's and the kicker's.
#[test]
fn an_x_of_the_mana_cost_is_the_kickers_too() {
    for (kicks, x, total) in [(0, 2, 3), (1, 0, 3), (1, 2, 7)] {
        let (mut g, card) = game(&KICKED_WITH_THE_SAME_X, &[(Mana::R, total)]);
        let came = cast(&mut g, card, 0, &[kicks, x], false);
        assert_eq!(came.affordable, Some(x));
        let spell = came.spell.expect("the exact mana casts it");
        assert_eq!((spell.kicked, spell.x, came.left), (kicks, x, 0));
    }
}

/// CR 107.3, 601.2h: "spend only black mana on X" says nothing of the mana its kicker is paid with.
#[test]
fn what_may_be_spent_on_x_does_not_bind_the_kicker() {
    let (mut g, card) = game(&BLACK_X, &[(Mana::R, 3), (Mana::B, 2)]);
    let came = cast(&mut g, card, 0, &[1, 2], false);
    assert_eq!(came.affordable, Some(2));
    assert_eq!((came.spell.map(|s| (s.kicked, s.x)), came.left), (Some((1, 2)), 0));
    // Red pays no part of X, though it would the kicker.
    let (mut g, card) = game(&BLACK_X, &[(Mana::R, 4), (Mana::B, 1)]);
    let came = cast(&mut g, card, 0, &[1, 2], false);
    assert_eq!(came.affordable, Some(1));
    assert!(came.spell.is_none());
}

/// CR 107.3a, 118.9, 601.2b: "exile a card with mana value X from your hand" announces X, up to the greatest mana value in the
/// hand, and takes a card of exactly that; an X no card there has is an announcement taken back (CR 734.1).
#[test]
fn an_alternative_cost_that_measures_x_announces_it() {
    for (x, exiled) in [(2, Some(0)), (4, Some(1)), (3, None), (0, None)] {
        let (mut g, card) = game(&SHOAL, &[]);
        let hand = [put(&mut g, &TWO, YOU, Zone::hand(YOU)), put(&mut g, &FOUR, YOU, Zone::hand(YOU))];
        let came = cast(&mut g, card, 1, &[x], false);
        assert_eq!(came.asked, [(true, 4)], "X, as far as the {{4}} card");
        assert_eq!(came.spell.as_ref().map(|s| (s.x, s.way)), exiled.map(|_| (x, 1)), "X {x}");
        let kept: Vec<bool> = hand.iter().map(|id| g.state.zone(Zone::hand(YOU)).contains(id)).collect();
        assert_eq!(kept, [exiled != Some(0), exiled != Some(1)], "X {x}");
    }
}

/// CR 107.3a, 118.9, 601.2b: "{R}, discard X cards" announces X, up to the other cards in the hand, and discards that many, its mana
/// paid once whatever X is; X may be 0, with an empty hand too.
#[test]
fn an_alternative_cost_that_discards_x_cards_announces_how_many() {
    for (held, x) in [(2, 0), (2, 1), (2, 2), (0, 0)] {
        let (mut g, card) = game(&DISCARDS_X, &[(Mana::R, 3)]);
        for _ in 0..held {
            put(&mut g, &TWO, YOU, Zone::hand(YOU));
        }
        let came = cast(&mut g, card, 1, &[x], false);
        assert_eq!(came.asked, [(true, held)], "X, as far as the hand goes");
        assert_eq!(came.spell.as_ref().map(|s| (s.x, s.way)), Some((x, 1)), "X {x} of {held}");
        assert_eq!(came.left, 2, "one {{R}}, whatever X is");
        assert_eq!((g.state.zone(Zone::hand(YOU)).len(), g.state.zone(Zone::graveyard(YOU)).len()), ((held - x) as usize, x as usize), "X {x} of {held}");
    }
}

/// CR 118.3, 601.2h: with no other card in the hand the way does not look payable - the spell itself is not in the hand to be
/// exiled - and, begun all the same, is taken back; with one it does look payable.
#[test]
fn a_way_that_measures_x_needs_a_card_to_measure() {
    for another in [false, true] {
        let (mut g, card) = game(&SHOAL, &[]);
        if another {
            put(&mut g, &TWO, YOU, Zone::hand(YOU));
        }
        g.run();
        let RequestKind::Priority { options } = g.pending().expect("priority").kind.clone() else { panic!("priority") };
        let way = options.iter().find(|o| o.source == Some(card) && o.index == 1).expect("every way is offered");
        assert_eq!(crate::actions::looks(&g, YOU, way), another);
        let came = cast(&mut g, card, 1, &[if another { 2 } else { 0 }], false);
        assert_eq!((came.asked, came.spell.is_some()), (vec![(true, if another { 2 } else { 0 })], another));
    }
}

/// CR 107.3b: cast without paying its mana cost, neither cost's X is announced, and X is 0; its kicker still is (CR 118.9d).
#[test]
fn a_free_cast_announces_no_x_and_still_its_kicker() {
    for (def, numbers) in [(&SHOAL, &[][..]), (&KICKED, &[1][..])] {
        let (mut g, _) = game(&LAND, &[(Mana::R, 2)]);
        let card = put(&mut g, def, YOU, Zone::exile(YOU));
        let grant = PlayGrant { instead: Some(ManaCost::ZERO), ..PlayGrant::CAST };
        g.state.permission_push(PlayPermission { what: Playable::Card(card), player: YOU, grant, by: Grant::new(card, AbilityRef::default()), turn: 0, timestamp: 0 });
        let came = cast(&mut g, card, 0, numbers, false);
        let spell = came.spell.expect("it is cast");
        let kicks = numbers.first().copied().unwrap_or(0);
        assert_eq!((spell.x, spell.counted, spell.kicked, came.left), (0, 0, kicks, 2 - 2 * kicks), "{}", def.name);
    }
}

/// CR 601.3a, 202.3e: a ban on spells of small mana value is lifted by an X the way can be announced with: exiling the {4} card
/// makes the spell's mana value 5, and nothing in the hand makes it 6.
#[test]
fn a_ban_is_judged_with_the_x_a_way_measures() {
    for (ban, offered) in [(&BAN_FOUR, true), (&BAN_FIVE, false)] {
        let (mut g, card) = game(&SHOAL, &[]);
        put(&mut g, &FOUR, YOU, Zone::hand(YOU));
        put(&mut g, ban, THEM, Zone::BATTLEFIELD);
        let came = cast(&mut g, card, 1, if offered { &[4] } else { &[] }, false);
        assert_eq!(came.spell.is_some(), offered, "{}", ban.name);
    }
}
