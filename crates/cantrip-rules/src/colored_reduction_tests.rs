//! "Spells ... you cast cost {W}{U}{B}{R}{G} less to cast. This effect reduces only the amount of colored mana you pay"
//! (Morophon, the Boundless; Bard Class, Edgewalker, Ragemonger, the Defiler cycle): `CostDelta::less_colored`, CR 601.2f,
//! 118.7. Whether the cast is offered (the advice) and what it takes from the pool once cast, for each kind of symbol the
//! player announces before the total cost is determined (CR 601.2b), beside increases and other reductions.
use crate::{Game, Setup, advice};
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};
const YOU: PlayerId = PlayerId(0);
static LAND: CardDef = CardDef { name: "Land", types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

fn yours(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed) -> bool {
    matches!(costed, Costed::Spell(_)) && q.controller(source) == player
}
fn colored_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    if yours(q, source, player, costed) { CostDelta::less_colored_only(mana("{W}{U}{B}{R}{G}")) } else { CostDelta::NONE }
}
fn spilling_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    if yours(q, source, player, costed) { CostDelta::less_mana(mana("{W}{U}{B}{R}{G}")) } else { CostDelta::NONE }
}
fn generic_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    if yours(q, source, player, costed) { CostDelta::less(1) } else { CostDelta::NONE }
}
fn black_more(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    if yours(q, source, player, costed) { CostDelta::more_mana(mana("{B}")) } else { CostDelta::NONE }
}
static COLORED: CardDef = CardDef { name: "Colored-only reducer", cost_changes: &[colored_less], ..LAND };
static SPILLING: CardDef = CardDef { name: "Spilling reducer", cost_changes: &[spilling_less], ..LAND };
static GENERIC: CardDef = CardDef { name: "Generic reducer", cost_changes: &[generic_less], ..LAND };
static TAX: CardDef = CardDef { name: "Black tax", cost_changes: &[black_more], ..LAND };

fn nothing(_: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> { Ok(()) }
static SORCERY: CardDef = CardDef { name: "Sorcery", has_cost: true, types: TypeSet::of(&[CardType::Sorcery]), spell: spell(&[], nothing), ..CardDef::BLANK };
static WHITE: CardDef = CardDef { name: "{3}{W}", cost: mana("{3}{W}"), ..SORCERY };
static FIVE: CardDef = CardDef { name: "{W}{U}{B}{R}{G}", cost: mana("{W}{U}{B}{R}{G}"), ..SORCERY };
static HYBRID: CardDef = CardDef { name: "{2}{W/U}{W/U}", cost: mana("{2}{W/U}{W/U}"), ..SORCERY };
static TWOBRID: CardDef = CardDef { name: "{2/W}", cost: mana("{2/W}"), ..SORCERY };
static PHYREXIAN: CardDef = CardDef { name: "{1}{W/P}", cost: mana("{1}{W/P}"), ..SORCERY };
static X_RED: CardDef = CardDef { name: "{X}{R}", cost: mana("{X}{R}"), ..SORCERY };
static ADDITIONAL: CardDef = CardDef { name: "{U} and {1}{U}", cost: mana("{U}"), additional_cost: Some(Cost::mana(mana("{1}{U}"))), ..SORCERY };
static ALTERNATIVE: CardDef = CardDef { name: "{7} or {1}{W}{W}", cost: mana("{7}"), ways: &[way(Cost::mana(mana("{1}{W}{W}")), ZoneKind::Hand, "{1}{W}{W}")], ..SORCERY };
static BIG: CardDef = CardDef { name: "{6}{W}", cost: mana("{6}{W}"), ..SORCERY };
static TRIPLE: CardDef = CardDef { name: "{1}{W}{W}{W}", cost: mana("{1}{W}{W}{W}"), ..SORCERY };
static PROCESSION: CardDef = CardDef { name: "{2/W}{2/W}{2/W}", cost: mana("{2/W}{2/W}{2/W}"), ..SORCERY };
fn nonland(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    !q.chars(id).is(CardType::Land)
}
/// "As an additional cost to cast this spell, you may sacrifice any number of nonland permanents. This spell costs {1} less to
/// cast for each permanent sacrificed this way." (Rottenmouth Viper's), on {5}{W}.
static VIPER: CardDef = CardDef {
    name: "{5}{W}, {1} less for each sacrificed",
    cost: mana("{5}{W}"),
    additional_cost: Some(measured(&cantrip_api::pay::chosen::SACRIFICE, nonland).less_for_each(1)),
    ..SORCERY
};
/// The same on {8}{W}, where the orders still lock in different totals once a permanent is sacrificed.
static BIG_VIPER: CardDef = CardDef { name: "{8}{W}, {1} less for each sacrificed", cost: mana("{8}{W}"), ..VIPER };
fn anything(_: &dyn Query, _: &Asker, _: ObjectId) -> bool {
    true
}
/// Counters removed from among permanents, as many as announced, what the number is said in words.
static COUNTERS_REMOVED: cantrip_api::pay::PayRule =
    cantrip_api::pay::PayRule { most: Some(|_, _, _| Some(9)), governs: "the number of counters you remove", ..cantrip_api::pay::chosen::REMOVE_COUNTERS_AMONG };
/// "As an additional cost to cast this spell, you may remove any number of +1/+1 counters from among ... This spell costs {2} less
/// to cast for each counter removed this way." (Hierophant Bio-Titan's), on {5}{W}.
static TITAN: CardDef = CardDef {
    name: "{5}{W}, {2} less for each counter",
    cost: mana("{5}{W}"),
    additional_cost: Some(
        Cost {
            parts: cantrip_api::pay::PayParts::of(cantrip_api::pay::PayPart {
                x: true,
                kind: Some(CounterKind::PlusOne),
                filter: Some(anything),
                ..cantrip_api::pay::PayPart::new(&COUNTERS_REMOVED, 0)
            }),
            ..Cost::NONE
        }
        .less_for_each(2),
    ),
    ..SORCERY
};
static BEAST: CardDef = CardDef { name: "Beast", types: TypeSet::of(&[CardType::Creature]), has_cost: true, cost: mana("{1}"), power: Some(1), toughness: Some(1), ..CardDef::BLANK };
/// "As an additional cost to cast creature spells, you may pay any amount of mana. If you do, that creature enters with that many
/// additional +1/+1 counters on it" (Chorus of the Conclave): the first replacement is another's, so the index is read.
static ANY_AMOUNT: CardDef = CardDef {
    name: "Any amount",
    types: TypeSet::of(&[CardType::Enchantment]),
    cost_options: &[CostOption {
        applies: |q, source, player, spell| q.controller(source) == player && q.chars(spell).is(CardType::Creature),
        cost: Cost::mana(mana("{1}")),
        change: CostDelta::NONE,
        any_number: Some(1),
    }],
    granted_replacements: &[
        granted_replacement(ReplacementKind::ZoneChange, |_, _, _, _| panic!("not the replacement named"), |_, _, _, _| {}, "another"),
        granted_replacement(
            ReplacementKind::ZoneChange,
            |_, _, affected, proposal| matches!(proposal, Proposal::ZoneChange(z) if z.object == affected && z.to.is(ZoneKind::Battlefield)),
            |q, _, _, proposal| {
                if let Proposal::ZoneChange(z) = proposal {
                    z.counters[CounterKind::PlusOne as usize] += q.replacement_value() as i32;
                }
            },
            "enters with that many additional +1/+1 counters",
        ),
    ],
    ..CardDef::BLANK
};
static TRINKET: CardDef = CardDef { name: "Trinket", types: TypeSet::of(&[CardType::Artifact]), ..CardDef::BLANK };
static SPELLS: [&CardDef; 17] = [&WHITE, &FIVE, &HYBRID, &TWOBRID, &PHYREXIAN, &X_RED, &ADDITIONAL, &ALTERNATIVE, &BIG, &TRIPLE, &PROCESSION, &VIPER, &BIG_VIPER, &TITAN, &TRINKET, &SORCERY, &BEAST];

fn runtime() -> Game {
    let mut defs: Vec<&'static CardDef> = vec![&LAND, &COLORED, &SPILLING, &GENERIC, &TAX, &ANY_AMOUNT];
    defs.extend(SPELLS);
    let cards = Box::leak(Box::new(CardTable::new(defs)));
    let deck = vec![cards.id_of(&LAND); 20];
    let mut g = Game::new(cards, &Setup { decks: vec![deck; 2], ..Default::default() });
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
    g
}
fn put(g: &mut Game, def: &'static CardDef, zone: Zone) -> ObjectId {
    let id = g.state.push_obj(Obj::new(g.cards.id_of(def), YOU, zone));
    g.state.zone_push(zone, id);
    g.state.see_statics();
    id
}
/// Mana of `mana` in the pool, `n` of it.
fn pool(g: &mut Game, mana: Mana, n: u32) {
    let source = put(g, &LAND, Zone::BATTLEFIELD);
    g.state.add_mana(YOU, mana, n, source, None, ManaLasts::Step, false);
}
fn options(g: &mut Game) -> Vec<ActionOption> {
    all_options(g).into_iter().filter(|o| crate::actions::looks(g, YOU, o)).collect()
}
/// Every option offered: a play the rules let be begun is offered whatever it costs.
fn all_options(g: &mut Game) -> Vec<ActionOption> {
    g.run();
    match &g.pending().expect("window").kind {
        RequestKind::Priority { options } | RequestKind::PayCosts { options, .. } => options.clone(),
        other => panic!("unexpected {other:?}"),
    }
}
fn offered(g: &mut Game, spell: ObjectId, index: u8) -> bool {
    options(g).iter().any(|o| o.kind == ActionKind::CastSpell && o.source == Some(spell) && o.index == index)
}
/// Casts `spell` by its way `index`, answering an X with `x` and every announcement of a symbol's payment (CR 601.2b) with
/// none chosen - each symbol announced as the color a reduction takes, as the question puts it - and pays from the pool.
fn cast(g: &mut Game, spell: ObjectId, index: u8, x: u32) {
    cast_choosing(g, spell, index, x, Vec::new());
}
/// `cast`, answering every announcement of a symbol's payment with `modes` chosen.
fn cast_choosing(g: &mut Game, spell: ObjectId, index: u8, x: u32, modes: Vec<u8>) {
    cast_with(g, spell, index, x, modes, None);
}
/// `cast`, answering the order of the cost reductions (CR 601.2f) with the `order`th total it offers, and asserting it is
/// asked: the totals it offers, as their labels name them.
fn cast_ordering(g: &mut Game, spell: ObjectId, order: u8) -> Vec<ManaCost> {
    cast_with(g, spell, 0, 0, Vec::new(), Some(order)).expect("the order is asked")
}
fn cast_with(g: &mut Game, spell: ObjectId, index: u8, x: u32, modes: Vec<u8>, order: Option<u8>) -> Option<Vec<ManaCost>> {
    let mut asked = None;
    let opts = all_options(g);
    let action = Action::of(opts.iter().find(|o| o.kind == ActionKind::CastSpell && o.source == Some(spell) && o.index == index).expect("offered"));
    let r = g.pending().unwrap().clone();
    g.answer(r.id, r.player, Answer::Act(action)).unwrap();
    g.run();
    loop {
        let Some(r) = g.pending().cloned() else { break };
        let answer = match &r.kind {
            RequestKind::ChooseModes { modes: labels, .. } if matches!(labels.first(), Some(Label::ReductionOrder(..))) => {
                asked = Some(labels.iter().filter_map(|l| match l { Label::ReductionOrder(t, _) => Some(*t), _ => None }).collect());
                Answer::Modes(vec![order.expect("the order is not asked here")])
            }
            RequestKind::ChooseModes { .. } => Answer::Modes(modes.clone()),
            RequestKind::PayCosts { announcing: true, .. } => Answer::Announce(x),
            // A permanent to sacrifice for a cost: the first offered.
            RequestKind::ChooseCards { purpose: Purpose::SacrificeCost, cards, .. } => Answer::Cards(cards[..1].to_vec()),
            RequestKind::ChooseCostPayment { choices, .. } => Answer::CostPayment(choices.iter().position(|c| c.kind == CostPaymentKind::Mana).unwrap_or(0)),
            RequestKind::PayCosts { mana_abilities: true, options, .. } => {
                Answer::Act(Action::of(options.iter().find(|o| o.kind == ActionKind::ConfirmCasting).expect("confirm")))
            }
            _ => break,
        };
        g.answer(r.id, r.player, answer).unwrap();
        g.run();
    }
    // On the stack as a new object (CR 400.7), paid for.
    assert!(!g.state.zone(Zone::hand(YOU)).contains(&spell) && g.state.stack.len() == 1, "cast, pending {:?}", g.pending().map(|r| &r.kind));
    asked
}
fn left(g: &Game) -> u32 {
    g.state.player(YOU).pool.total()
}

/// The point of the wording: {3}{W} costs {3}, not {0} - the {U}{B}{R}{G} the cost lacks take nothing off its generic mana.
#[test]
fn generic_mana_is_never_reduced() {
    for (mana, payable) in [(2, false), (3, true)] {
        let mut g = runtime();
        put(&mut g, &COLORED, Zone::BATTLEFIELD);
        let spell = put(&mut g, &WHITE, Zone::hand(YOU));
        pool(&mut g, Mana::C, mana);
        assert_eq!(offered(&mut g, spell, 0), payable, "{mana} mana");
        if payable {
            cast(&mut g, spell, 0, 0);
            assert_eq!(left(&g), 0);
        }
    }
    // The menu's total says so (CR 601.2f, `cast_total`).
    let mut g = runtime();
    put(&mut g, &COLORED, Zone::BATTLEFIELD);
    let spell = put(&mut g, &WHITE, Zone::hand(YOU));
    pool(&mut g, Mana::C, 3);
    let option = options(&mut g).into_iter().find(|o| o.source == Some(spell)).expect("offered");
    assert_eq!(advice::cast_total(&advice::Advice::new(&g), YOU, &option).map(|(_, total, _)| total), Some(mana("{3}")));
}

/// One of each color off five colors: free; two reducers take two of each (cumulative), never the generic.
#[test]
fn the_whole_colored_cost_comes_off_and_two_reducers_take_two() {
    let mut g = runtime();
    put(&mut g, &COLORED, Zone::BATTLEFIELD);
    let spell = put(&mut g, &FIVE, Zone::hand(YOU));
    assert!(offered(&mut g, spell, 0));
    cast(&mut g, spell, 0, 0);
    for (reducers, mana, payable) in [(2, 1, false), (2, 2, true)] {
        let mut g = runtime();
        for _ in 0..reducers {
            put(&mut g, &COLORED, Zone::BATTLEFIELD);
        }
        let spell = put(&mut g, &TRIPLE, Zone::hand(YOU));
        // {1}{W}{W}{W} less {W}{W}: {1}{W}.
        pool(&mut g, Mana::W, mana);
        assert_eq!(offered(&mut g, spell, 0), payable);
        if payable {
            cast(&mut g, spell, 0, 0);
            assert_eq!(left(&g), 0);
        }
    }
}

/// Morophon's ruling: {2}{W/U}{W/U} may be announced as {2}{W}{U} and costs {2} (CR 601.2b); {2/W} announced as {W} costs
/// nothing (CR 107.4e, 118.13a); {1}{W/P} with the {W/P} paid with mana costs {1} (CR 107.4f) - offered with a life total
/// too low to pay 2 life.
#[test]
fn announced_symbols_are_reduced_as_the_color_announced() {
    for (mana, payable) in [(1, false), (2, true)] {
        let mut g = runtime();
        put(&mut g, &COLORED, Zone::BATTLEFIELD);
        let spell = put(&mut g, &HYBRID, Zone::hand(YOU));
        pool(&mut g, Mana::C, mana);
        assert_eq!(offered(&mut g, spell, 0), payable, "hybrid, {mana} mana");
        if payable {
            cast(&mut g, spell, 0, 0);
            assert_eq!(left(&g), 0);
        }
    }
    let mut g = runtime();
    put(&mut g, &COLORED, Zone::BATTLEFIELD);
    let spell = put(&mut g, &TWOBRID, Zone::hand(YOU));
    assert!(offered(&mut g, spell, 0), "{{2/W}} as {{W}}: nothing");
    cast(&mut g, spell, 0, 0);
    for (mana, payable) in [(0, false), (1, true)] {
        let mut g = runtime();
        g.state.update_player(YOU, |p| p.life = 1);
        put(&mut g, &COLORED, Zone::BATTLEFIELD);
        let spell = put(&mut g, &PHYREXIAN, Zone::hand(YOU));
        pool(&mut g, Mana::C, mana);
        assert_eq!(offered(&mut g, spell, 0), payable, "Phyrexian, {mana} mana");
        if payable {
            cast(&mut g, spell, 0, 0);
            assert_eq!(left(&g), 0);
            assert_eq!(g.state.player(YOU).life, 1);
        }
    }
}

/// X is generic mana (CR 107.4b): {X}{R} for X = 2 costs {2}, paid with colorless mana and one of three left. Additional and
/// alternative costs are part of the total cost it reduces (CR 601.2f; the rulings): {U} plus {1}{U} costs {1}{U}; {1}{W}{W}
/// instead of {7} costs {1}{W}.
#[test]
fn x_additional_and_alternative_costs() {
    let mut g = runtime();
    put(&mut g, &COLORED, Zone::BATTLEFIELD);
    let spell = put(&mut g, &X_RED, Zone::hand(YOU));
    pool(&mut g, Mana::C, 3);
    cast(&mut g, spell, 0, 2);
    assert_eq!(left(&g), 1);
    // {1}{U} left: a {C} and a {W} never pay it, a {C} and a {U} do.
    for (other, payable) in [(Mana::W, false), (Mana::U, true)] {
        let mut g = runtime();
        put(&mut g, &COLORED, Zone::BATTLEFIELD);
        let spell = put(&mut g, &ADDITIONAL, Zone::hand(YOU));
        pool(&mut g, Mana::C, 1);
        pool(&mut g, other, 1);
        assert_eq!(offered(&mut g, spell, 0), payable, "additional");
        if payable {
            cast(&mut g, spell, 0, 0);
            assert_eq!(left(&g), 0);
        }
    }
    for (mana, payable) in [(Mana::C, false), (Mana::W, true)] {
        let mut g = runtime();
        put(&mut g, &COLORED, Zone::BATTLEFIELD);
        let spell = put(&mut g, &ALTERNATIVE, Zone::hand(YOU));
        pool(&mut g, Mana::C, 1);
        pool(&mut g, mana, 1);
        assert_eq!(offered(&mut g, spell, 1), payable, "alternative");
        if payable {
            cast(&mut g, spell, 1, 0);
            assert_eq!(left(&g), 0);
        }
    }
}
/// Increases come first (CR 601.2f): a "{B} more" is black mana it takes off - {3}{W} plus {B} costs {3}.
#[test]
fn an_increase_is_reduced_too() {
    for (mana, payable) in [(2, false), (3, true)] {
        let mut g = runtime();
        put(&mut g, &TAX, Zone::BATTLEFIELD);
        put(&mut g, &COLORED, Zone::BATTLEFIELD);
        let spell = put(&mut g, &WHITE, Zone::hand(YOU));
        pool(&mut g, Mana::C, mana);
        assert_eq!(offered(&mut g, spell, 0), payable);
        if payable {
            cast(&mut g, spell, 0, 0);
            assert_eq!(left(&g), 0);
        }
    }
}

/// Beside a reduction that takes generic mana where a color is missing (Avatar Aang's {W}{U}{B}{R}{G}, CR 118.7c), the player
/// applies them in any order (CR 601.2f): {6}{W} is {1} with the colored-only one first, and that is what is offered and
/// paid. Beside a generic reduction, {3}{W} under "{1} less" costs {2}.
#[test]
fn beside_other_reductions() {
    // The cheapest order is the default and the first offered; the other is the player's to choose (CR 601.2f), paid in full.
    for (n, order) in [(0, None), (1, Some(0)), (2, Some(1)), (3, Some(1))] {
        let mut g = runtime();
        put(&mut g, &SPILLING, Zone::BATTLEFIELD);
        put(&mut g, &COLORED, Zone::BATTLEFIELD);
        let spell = put(&mut g, &BIG, Zone::hand(YOU));
        pool(&mut g, Mana::C, n);
        assert_eq!(offered(&mut g, spell, 0), order.is_some(), "{n} mana");
        if let Some(order) = order {
            assert_eq!(cast_ordering(&mut g, spell, order), [mana("{1}"), mana("{2}")]);
            assert_eq!(left(&g), n - 1 - u32::from(order));
        }
    }
    // Where every order comes to the same total, nothing is asked: {W}{U}{B}{R}{G} is free either way.
    let mut g = runtime();
    put(&mut g, &SPILLING, Zone::BATTLEFIELD);
    put(&mut g, &COLORED, Zone::BATTLEFIELD);
    let spell = put(&mut g, &FIVE, Zone::hand(YOU));
    cast(&mut g, spell, 0, 0);
    for (mana, payable) in [(1, false), (2, true)] {
        let mut g = runtime();
        put(&mut g, &GENERIC, Zone::BATTLEFIELD);
        put(&mut g, &COLORED, Zone::BATTLEFIELD);
        let spell = put(&mut g, &WHITE, Zone::hand(YOU));
        pool(&mut g, Mana::C, mana);
        assert_eq!(offered(&mut g, spell, 0), payable);
        if payable {
            cast(&mut g, spell, 0, 0);
            assert_eq!(left(&g), 0);
        }
    }
}

/// The advice of how to announce {2/W} under "{1} less" with one colorless mana is {2} (CR 601.2b, 118.7a): judged by the total
/// the reduction makes of each announcement, not by the cost before it, which only {W} or {2} would pay.
#[test]
fn the_advice_of_a_monocolored_hybrid_announcement_reads_the_reductions() {
    let mut g = runtime();
    put(&mut g, &GENERIC, Zone::BATTLEFIELD);
    let spell = put(&mut g, &TWOBRID, Zone::hand(YOU));
    pool(&mut g, Mana::C, 1);
    let opts = all_options(&mut g);
    let action = Action::of(opts.iter().find(|o| o.kind == ActionKind::CastSpell && o.source == Some(spell)).expect("offered"));
    let r = g.pending().unwrap().clone();
    g.answer(r.id, r.player, Answer::Act(action)).unwrap();
    g.run();
    let Some(RequestKind::ChooseModes { modes, affordable, .. }) = g.pending().map(|r| &r.kind) else { panic!("the {{2/W}} is announced") };
    assert_eq!(modes, &[Label::PayGeneric(Color::White)]);
    assert_eq!(affordable, &[0]);
}

/// The order (CR 601.2f) is asked once every other reduction the cast makes is known, so each option names the total it
/// locks in. {5}{W} that costs {1} less for each permanent sacrificed, under a colored-only and a spilling {W}{U}{B}{R}{G}:
/// sacrificing none, the colored-only first leaves {0} and the spilling first {1} - asked, both named truly; sacrificing one,
/// that {1} comes off the {1} too, both orders lock in {0}, and nothing is asked.
#[test]
fn the_order_names_the_totals_it_locks_in() {
    let mut g = runtime();
    put(&mut g, &SPILLING, Zone::BATTLEFIELD);
    put(&mut g, &COLORED, Zone::BATTLEFIELD);
    put(&mut g, &TRINKET, Zone::BATTLEFIELD);
    let spell = put(&mut g, &VIPER, Zone::hand(YOU));
    pool(&mut g, Mana::C, 1);
    assert_eq!(cast_with(&mut g, spell, 0, 0, Vec::new(), Some(1)), Some(vec![ManaCost::ZERO, mana("{1}")]));
    assert_eq!(left(&g), 0);
    let mut g = runtime();
    put(&mut g, &SPILLING, Zone::BATTLEFIELD);
    put(&mut g, &COLORED, Zone::BATTLEFIELD);
    let trinket = put(&mut g, &TRINKET, Zone::BATTLEFIELD);
    let spell = put(&mut g, &VIPER, Zone::hand(YOU));
    assert_eq!(cast_with(&mut g, spell, 0, 1, Vec::new(), None), None);
    assert!(!g.state.battlefield().contains(&trinket), "sacrificed");
    // {8}{W} sacrificing one: {2} or {3}, and the dearer chosen is what is paid - three mana, none left.
    let mut g = runtime();
    put(&mut g, &SPILLING, Zone::BATTLEFIELD);
    put(&mut g, &COLORED, Zone::BATTLEFIELD);
    put(&mut g, &TRINKET, Zone::BATTLEFIELD);
    let spell = put(&mut g, &BIG_VIPER, Zone::hand(YOU));
    pool(&mut g, Mana::C, 3);
    assert_eq!(cast_with(&mut g, spell, 0, 1, Vec::new(), Some(1)), Some(vec![mana("{2}"), mana("{3}")]));
    assert_eq!(left(&g), 0);
}

/// What the announcement of `def`'s number says it is, and the reduction for each sacrifice its prompt is told of.
fn announcement(def: &'static CardDef) -> (&'static str, Option<u8>) {
    let mut g = runtime();
    let trinket = put(&mut g, &TRINKET, Zone::BATTLEFIELD);
    let mut cx = crate::Cx { g: &mut g, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
    cantrip_api::Game::add_counters_by(&mut cx, YOU, trinket, CounterKind::PlusOne, 2);
    let spell = put(&mut g, def, Zone::hand(YOU));
    pool(&mut g, Mana::W, 6);
    let opts = all_options(&mut g);
    let action = Action::of(opts.iter().find(|o| o.kind == ActionKind::CastSpell && o.source == Some(spell)).expect("offered"));
    let r = g.pending().unwrap().clone();
    g.answer(r.id, r.player, Answer::Act(action)).unwrap();
    g.run();
    let r = g.pending().expect("the number is announced").clone();
    let RequestKind::PayCosts { source, announcing: true, governs, .. } = r.kind else { panic!("expected the announcement, got {:?}", r.kind) };
    let sacrifices = advice::Advice::new(&g);
    let each = advice::sacrifices_for_reduction(&sacrifices, source, YOU).map(|(each, _)| each);
    (governs, each)
}

/// CR 601.2b: a reduction "for each" of something other than permanents sacrificed is announced in the words of the cost's own
/// part, and the prompt speaks of no sacrifice; one for each permanent sacrificed keeps the sacrifice's caption.
#[test]
fn a_reduction_for_each_counter_removed_is_not_announced_as_a_sacrifice() {
    assert_eq!(announcement(&TITAN), ("the number of counters you remove", None));
    assert_eq!(announcement(&VIPER), ("", Some(1)));
}

/// CR 601.2b, 601.2f, 614.1c: an optional cost of any amount of mana is announced as a number, asked of the spells it applies to
/// alone and once for each permanent that has it, is part of the total cost, and gives the spell its replacement effect with that
/// number. None paid gives nothing, and the spell is offered for its own cost.
#[test]
fn an_optional_cost_of_any_amount_of_mana_counts_what_was_paid() {
    for (sources, amount, counters) in [(1, 3, 3), (2, 2, 4), (1, 0, 0), (0, 0, 0)] {
        let mut g = runtime();
        for _ in 0..sources {
            put(&mut g, &ANY_AMOUNT, Zone::BATTLEFIELD);
        }
        let spell = put(&mut g, &BEAST, Zone::hand(YOU));
        pool(&mut g, Mana::C, 1 + counters);
        assert!(offered(&mut g, spell, 0));
        cast(&mut g, spell, 0, amount);
        assert_eq!(left(&g), 0, "{sources} sources, {amount} announced");
        let on_stack = g.state.stack[0].object;
        let replacements = g.state.effects.iter().filter(|e| e.affected == on_stack && matches!(e.kind, EffectKind::Replacement { value, index: 1, .. } if value == amount)).count();
        assert_eq!(replacements, if amount == 0 { 0 } else { sources }, "{sources} sources, {amount} announced");
    }
    // A spell that isn't a creature is asked nothing: nothing more is paid.
    let mut g = runtime();
    put(&mut g, &ANY_AMOUNT, Zone::BATTLEFIELD);
    let spell = put(&mut g, &SORCERY, Zone::hand(YOU));
    pool(&mut g, Mana::C, 5);
    cast(&mut g, spell, 0, 2);
    assert_eq!(left(&g), 5);
}
