use crate::{Cx, Game, Setup};
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);
const COUNTER_COST: Cost = remove_any_number_of_counters(CounterKind::Charge);

fn add_x(g: &mut dyn cantrip_api::Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    g.add_mana(asker.controller, Mana::G, g.mana_ability_x().unwrap_or(0));
    Ok(())
}
fn add_one_plus_x(g: &mut dyn cantrip_api::Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    g.add_mana(asker.controller, Mana::G, 1 + g.mana_ability_x().unwrap_or(0));
    Ok(())
}
fn nothing(_: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> { Ok(()) }

static FILLER: CardDef = CardDef { name: "Mana cost filler", types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };
static STORE: CardDef = CardDef {
    name: "Mana counter store", types: TypeSet::of(&[CardType::Land]),
    abilities: &[mana_ability(TAP.and(COUNTER_COST), add_by(add_x), "{T}, Remove any number of charge counters: Add that much {G}.").x_is_mana_amount()],
    ..CardDef::BLANK
};
static BATTERY: CardDef = CardDef {
    name: "Mana counter battery", types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[mana_ability(TAP.and(COUNTER_COST), add_by(add_one_plus_x), "{T}, Remove any number of charge counters: Add {G} and that much more.").x_is_mana_amount()],
    ..CardDef::BLANK
};
static REPEAT: CardDef = CardDef {
    name: "Mana counter repeat", abilities: &[mana_ability(COUNTER_COST, add_by(add_x), "Remove any number of charge counters: Add that much {G}.").x_is_mana_amount()],
    ..BATTERY
};
static SACRIFICE: CardDef = CardDef {
    name: "Mana counter sacrifice", abilities: &[mana_ability(COUNTER_COST.and(SACRIFICE_THIS), add_by(add_x), "Remove any number of charge counters, sacrifice this: Add that much {G}.").x_is_mana_amount()],
    ..BATTERY
};
static EXILE: CardDef = CardDef {
    name: "Mana counter exile", abilities: &[mana_ability(COUNTER_COST.and(EXILE_THIS), add_by(add_x), "Remove any number of charge counters, exile this: Add that much {G}.").x_is_mana_amount()],
    ..BATTERY
};
static FIXED: CardDef = CardDef {
    name: "Mana counter fixed", abilities: &[mana_ability(COUNTER_COST.and(remove_counters(CounterKind::Charge, 2)), add_by(add_x), "Remove two charge counters and any number more: Add that much {G}.").x_is_mana_amount()],
    ..BATTERY
};
static ONE_OR_MORE: CardDef = CardDef {
    name: "Mana counter one or more", abilities: &[mana_ability(TAP.and(remove_one_or_more_counters(CounterKind::Charge)), add_by(add_x), "{T}, Remove one or more charge counters: Add that much {G}.").x_is_mana_amount()],
    ..BATTERY
};
fn two_mana_from_a_land(q: &dyn Query, _: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ManaProduction(p) if p.total() >= 2 && q.chars(p.permanent).is(CardType::Land))
}
fn colorless(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::ManaProduction(p) = proposal { p.mana = ManaPool::default(); p.mana.0[Mana::C as usize] = 1; }
}
static SPHERE: CardDef = CardDef {
    name: "Mana counter Sphere", types: TypeSet::of(&[CardType::Artifact]),
    replacements: &[replacement(ReplacementKind::ManaProduction, two_mana_from_a_land, colorless, "produces {C} instead")],
    ..CardDef::BLANK
};
static PAID: CardDef = CardDef {
    name: "Mana counter paid", abilities: &[mana_ability(COUNTER_COST.and(cost("{X}, {T}")), add_by(add_x), "{X}, {T}, Remove X charge counters: Add X {G}.").x_is_mana_amount()],
    ..BATTERY
};
static MANA_X: CardDef = CardDef {
    name: "Mana own X", abilities: &[mana_ability(cost("{X}, {T}"), add_by(add_x), "{X}, {T}: Add X {G}.").x_is_mana_amount()],
    ..BATTERY
};
fn add_x_of_the_chosen_color(g: &mut dyn cantrip_api::Game, asker: &Asker, color: Option<Color>) -> Result<(), Suspend> {
    g.add_mana(asker.controller, color.expect("a color").mana(), g.mana_ability_x().unwrap_or(0));
    Ok(())
}
static COLORS: CardDef = CardDef {
    name: "Mana counter colors", abilities: &[mana_ability(cost("{1}").and(COUNTER_COST), add_by(add_x_of_the_chosen_color).choose_color(), "{1}, Remove X charge counters: Add X mana of any one color.").x_is_mana_amount()],
    ..BATTERY
};
static SPELL: CardDef = CardDef {
    name: "Mana cost X spell", cost: mana("{X}"), has_cost: true, types: TypeSet::of(&[CardType::Sorcery]),
    spell: spell(&[], nothing), ..CardDef::BLANK
};

fn game() -> Game {
    let table = Box::leak(Box::new(CardTable::new([&FILLER, &STORE, &BATTERY, &REPEAT, &SACRIFICE, &EXILE, &FIXED, &ONE_OR_MORE, &SPHERE, &PAID, &MANA_X, &COLORS, &SPELL, &SPLIT_MANA, &SPLIT_ABILITY, &TAPPER, &TOKEN])));
    let deck = vec![table.id_of(&FILLER); 20];
    let mut game = Game::new(table, &Setup { decks: vec![deck.clone(), deck], ..Default::default() });
    game.verify = true;
    while !game.state.agenda.is_empty() { game.state.frame_remove(0); }
    game.state.update_turn(|t| { t.active = YOU; t.priority = YOU; t.set_step(Step::PrecombatMain); });
    game.state.frame_push(Frame::new(FrameKind::Priority));
    game.state.update_player(YOU, |p| p.turn_began = 1);
    game
}
fn put(game: &mut Game, def: &'static CardDef, zone: Zone) -> ObjectId {
    let id = game.state.push_obj(Obj::new(game.cards.id_of(def), YOU, zone));
    game.state.zone_push(zone, id);
    game.state.update_obj(id, |o| o.x = 9);
    if zone.is(ZoneKind::Battlefield) {
        let mut cx = Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        crate::counters::put(&mut cx, id, CounterKind::Charge, 5, YOU, crate::counters::How::Effect);
    }
    game.state.see_statics();
    id
}
fn next(game: &mut Game) -> Request { game.run(); game.pending().cloned().expect("a request") }
fn answer(game: &mut Game, answer: Answer) {
    let request = game.pending().cloned().expect("a request");
    game.answer(request.id, request.player, answer).expect("legal answer");
    game.run();
}
fn act(game: &mut Game, source: ObjectId) {
    let request = next(game);
    let options = match &request.kind {
        RequestKind::Priority { options } | RequestKind::PayCosts { options, .. } => options,
        other => panic!("expected an action window: {other:?}"),
    };
    let option = options.iter().find(|o| o.source == Some(source)).expect("ability or spell offered");
    let action = Action::of(option);
    answer(game, Answer::Act(action));
}
fn announce(game: &mut Game, value: u32, most: u32) {
    assert!(matches!(game.pending().map(|r| &r.kind), Some(RequestKind::PayCosts { announcing: true, most: m, .. }) if *m == most), "expected X bounded by {most}: {:?}", game.pending());
    answer(game, Answer::Announce(value));
    finish_cost_order(game);
}
fn finish_cost_order(game: &mut Game) {
    while let Some(Request { kind: RequestKind::ChooseCostPayment { choices, .. }, .. }) = game.pending() {
        let chosen = choices.iter().position(|c| c.kind == CostPaymentKind::Tap)
            .or_else(|| choices.iter().position(|c| c.kind == CostPaymentKind::Mana))
            .or_else(|| choices.iter().position(|c| c.kind == CostPaymentKind::Counters)).unwrap_or(0);
        answer(game, Answer::CostPayment(chosen));
    }
}
fn finish_payment(game: &mut Game) {
    if let Some(Request { kind: RequestKind::PayCosts { announcing: false, options, .. }, .. }) = game.pending() {
        let option = options.iter().find(|o| o.kind == ActionKind::ConfirmCasting).expect("pool pays");
        let action = Action::of(option); answer(game, Answer::Act(action));
        finish_cost_order(game);
    }
}

#[test]
fn a_counter_mana_ability_announces_pays_and_resolves_immediately() {
    let mut game = game(); let source = put(&mut game, &STORE, Zone::BATTLEFIELD);
    act(&mut game, source);
    assert!(!game.state.obj(source).tapped);
    announce(&mut game, 2, 5);
    assert_eq!(game.state.obj(source).counters(CounterKind::Charge), 3);
    assert_eq!(game.state.player(YOU).pool.get(Mana::G), 2);
    assert_eq!(game.state.obj(source).x, 9);
    assert!(game.state.stack.is_empty()); assert!(game.state.obj(source).tapped);
}

#[test]
fn zero_counters_still_allows_a_battery_to_add_its_fixed_mana() {
    let mut game = game(); let source = put(&mut game, &BATTERY, Zone::BATTLEFIELD);
    game.state.update_obj(source, |o| o.remove_counters(CounterKind::Charge, 5));
    act(&mut game, source); announce(&mut game, 0, 0);
    assert_eq!(game.state.player(YOU).pool.get(Mana::G), 1);
    assert!(game.state.obj(source).tapped);
}

#[test]
fn announcing_too_many_counters_is_rejected_without_paying() {
    let mut game = game(); let source = put(&mut game, &STORE, Zone::BATTLEFIELD);
    act(&mut game, source); let request = game.pending().cloned().unwrap();
    assert!(game.answer(request.id, request.player, Answer::Announce(6)).is_err());
    assert_eq!(game.state.obj(source).counters(CounterKind::Charge), 5);
    assert!(!game.state.obj(source).tapped);
}

#[test]
fn cancelling_the_announcement_pays_no_cost() {
    let mut game = game(); let source = put(&mut game, &STORE, Zone::BATTLEFIELD);
    act(&mut game, source);
    let option = match &game.pending().unwrap().kind {
        RequestKind::PayCosts { announcing: true, options, .. } => options.iter().find(|o| o.kind == ActionKind::CancelCasting).unwrap(),
        other => panic!("expected announcement: {other:?}"),
    };
    let action = Action::of(option); answer(&mut game, Answer::Act(action));
    assert_eq!(game.state.obj(source).counters(CounterKind::Charge), 5);
    assert!(!game.state.obj(source).tapped); assert_eq!(game.state.obj(source).x, 9);
    assert!(!game.log.iter().any(|r| matches!(r.event, Event::AbilityActivated { source: s, .. } if s == source)));
}

#[test]
fn repeated_activations_each_have_their_own_x() {
    let mut game = game(); let source = put(&mut game, &REPEAT, Zone::BATTLEFIELD);
    act(&mut game, source); announce(&mut game, 2, 5);
    act(&mut game, source); announce(&mut game, 1, 3);
    assert_eq!(game.state.player(YOU).pool.get(Mana::G), 3);
    assert_eq!(game.state.obj(source).counters(CounterKind::Charge), 2);
    assert_eq!(game.state.obj(source).x, 9);
}

/// Two counters may be spent in two activations, each of its own color, and {R}{G} is told to be payable; one counter is one
/// activation that makes mana, of one color (CR 605.3a, 118.3).
#[test]
fn counters_split_between_activations_are_counted_for_each_color() {
    let mut game = game(); let source = put(&mut game, &COLORS, Zone::BATTLEFIELD);
    game.state.add_mana(YOU, Mana::C, 2, source, None, ManaLasts::Step, false);
    let covers = |game: &mut Game, counters: i32, owed: &str| {
        let mut cx = Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        let now = cx.s().obj(source).counters(CounterKind::Charge);
        crate::counters::remove(&mut cx, source, CounterKind::Charge, now - counters);
        crate::mana::available::available_worked_out(&cx, YOU).covers(&mana(owed))
    };
    assert!(covers(&mut game, 5, "{R}{G}"));
    assert!(covers(&mut game, 2, "{R}{G}"));
    assert!(!covers(&mut game, 1, "{R}{G}"));
    assert!(covers(&mut game, 1, "{R}"));
    assert!(!covers(&mut game, 0, "{R}"));
}

#[test]
fn paying_with_source_sacrifice_keeps_the_activation_x() {
    let mut game = game(); let source = put(&mut game, &SACRIFICE, Zone::BATTLEFIELD);
    act(&mut game, source); announce(&mut game, 2, 5);
    assert!(game.state.obj(source).became.is_some());
    assert_eq!(game.state.player(YOU).pool.get(Mana::G), 2);
    assert_eq!(game.state.obj(source).x, 9);
}

#[test]
fn mana_and_counter_costs_use_one_announcement() {
    let mut game = game(); let source = put(&mut game, &PAID, Zone::BATTLEFIELD);
    game.state.add_mana(YOU, Mana::C, 2, source, None, ManaLasts::Step, false);
    act(&mut game, source); announce(&mut game, 2, 5); finish_payment(&mut game);
    assert_eq!(game.state.player(YOU).pool.get(Mana::G), 2);
    assert_eq!(game.state.player(YOU).pool.get(Mana::C), 0);
    assert_eq!(game.state.obj(source).counters(CounterKind::Charge), 3);
    assert_eq!(game.state.obj(source).x, 9);
}

#[test]
fn a_nested_mana_activation_restores_the_outer_activations_different_x() {
    let mut game = game();
    let outer = put(&mut game, &PAID, Zone::BATTLEFIELD);
    let inner = put(&mut game, &STORE, Zone::BATTLEFIELD);
    game.state.add_mana(YOU, Mana::C, 1, outer, None, ManaLasts::Step, false);
    act(&mut game, outer); announce(&mut game, 3, 5);
    act(&mut game, inner); announce(&mut game, 2, 5); finish_payment(&mut game);
    assert_eq!(game.state.player(YOU).pool.get(Mana::G), 3);
    assert_eq!(game.state.player(YOU).pool.get(Mana::C), 0);
    assert_eq!(game.state.obj(outer).counters(CounterKind::Charge), 2);
    assert_eq!(game.state.obj(inner).counters(CounterKind::Charge), 3);
    assert_eq!(game.state.obj(outer).x, 9);
    assert_eq!(game.state.obj(inner).x, 9);
    assert_eq!(game.mana_activation_x, None);
}

#[test]
fn a_mana_symbol_x_is_not_written_into_the_permanent() {
    let mut game = game(); let source = put(&mut game, &MANA_X, Zone::BATTLEFIELD);
    game.state.add_mana(YOU, Mana::C, 2, source, None, ManaLasts::Step, false);
    act(&mut game, source); announce(&mut game, 2, u32::MAX); finish_payment(&mut game);
    assert_eq!(game.state.player(YOU).pool.get(Mana::G), 2);
    assert_eq!(game.state.player(YOU).pool.get(Mana::C), 0);
    assert_eq!(game.state.obj(source).x, 9);
}

#[test]
fn mana_activated_during_payment_does_not_replace_the_parent_spells_x() {
    let mut game = game(); let source = put(&mut game, &BATTERY, Zone::BATTLEFIELD);
    let spell = put(&mut game, &SPELL, Zone::hand(YOU));
    act(&mut game, spell); announce(&mut game, 3, i32::MAX as u32);
    act(&mut game, source); announce(&mut game, 2, 5); finish_payment(&mut game);
    assert_eq!(game.state.player(YOU).pool.total(), 0);
    assert_eq!(game.state.stack.last().unwrap().x, 3);
    assert_eq!(game.state.obj(source).x, 9);
    assert_eq!(game.state.obj(source).counters(CounterKind::Charge), 3);
}

#[test]
fn paying_counters_before_exiling_the_source_keeps_the_activation_x() {
    let mut game = game(); let source = put(&mut game, &EXILE, Zone::BATTLEFIELD);
    act(&mut game, source); announce(&mut game, 2, 5);
    let moved = game.state.obj(source).became.expect("exiled as a cost");
    assert!(game.state.obj(moved).zone.is(ZoneKind::Exile));
    assert_eq!(game.state.obj(source).counters(CounterKind::Charge), 3);
    assert_eq!(game.state.player(YOU).pool.get(Mana::G), 2);
    assert_eq!(game.state.obj(source).x, 9);
}

#[test]
fn fixed_and_variable_removal_cannot_spend_the_same_counters_twice() {
    let mut game = game(); let source = put(&mut game, &FIXED, Zone::BATTLEFIELD);
    act(&mut game, source); announce(&mut game, 3, 3);
    assert_eq!(game.state.obj(source).counters(CounterKind::Charge), 0);
    assert_eq!(game.state.player(YOU).pool.get(Mana::G), 3);
}

/// "One or more" (`PayRule::least`): X = 0 is refused, and with no counter the ability can't be activated (CR 118.3).
#[test]
fn one_or_more_counters_is_never_none() {
    let mut game = game(); let source = put(&mut game, &ONE_OR_MORE, Zone::BATTLEFIELD);
    act(&mut game, source); let request = game.pending().cloned().unwrap();
    assert!(game.answer(request.id, request.player, Answer::Announce(0)).is_err());
    announce(&mut game, 1, 5);
    assert_eq!(game.state.obj(source).counters(CounterKind::Charge), 4);
    assert_eq!(game.state.player(YOU).pool.get(Mana::G), 1);

    let mut game = self::game(); let source = put(&mut game, &ONE_OR_MORE, Zone::BATTLEFIELD);
    game.state.update_obj(source, |o| o.remove_counters(CounterKind::Charge, 5));
    match next(&mut game).kind {
        RequestKind::Priority { options } => assert!(options.iter().all(|o| o.source != Some(source))),
        other => panic!("expected priority: {other:?}"),
    }
}

#[test]
fn could_produce_ignores_counter_cost_payability_and_includes_the_two_mana_replacement() {
    let mut game = game(); let source = put(&mut game, &STORE, Zone::BATTLEFIELD);
    game.state.update_obj(source, |o| o.remove_counters(CounterKind::Charge, 5));
    let types = |game: &mut Game| {
        let cx = Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        crate::mana::yields::producible_types(&cx, source)
    };
    assert_eq!(types(&mut game), (ColorSet::of(Color::Green), false));
    put(&mut game, &SPHERE, Zone::BATTLEFIELD);
    assert_eq!(types(&mut game), (ColorSet::of(Color::Green), true));
    assert_eq!(game.state.obj(source).counters(CounterKind::Charge), 0);
    assert_eq!(game.state.obj(source).x, 9);
    assert_eq!(game.state.player(YOU).pool.total(), 0);
}

/// Two fixed removals of three, six between them, and any number more: from five
/// counters no X is payable, so activating it pays nothing and adds nothing (CR 118.3).
const SPLIT: Cost = remove_counters(CounterKind::Charge, 3).and(remove_counters(CounterKind::Charge, 3)).and(COUNTER_COST);
static SPLIT_MANA: CardDef = CardDef {
    name: "Mana counter split", abilities: &[mana_ability(SPLIT, add_by(add_x), "Remove three charge counters, three more, and any number more: Add that much {G}.").x_is_mana_amount()],
    ..BATTERY
};
static SPLIT_ABILITY: CardDef = CardDef {
    name: "Counter split ability", abilities: &[ability(SPLIT, nothing, "Remove three charge counters, three more, and any number more: Nothing.")],
    ..BATTERY
};
#[test]
fn fixed_components_beyond_the_counters_leave_no_x_to_announce() {
    for def in [&SPLIT_MANA, &SPLIT_ABILITY] {
        let mut game = game(); let source = put(&mut game, def, Zone::BATTLEFIELD);
        act(&mut game, source);
        assert!(!matches!(game.pending().map(|r| &r.kind), Some(RequestKind::PayCosts { announcing: true, .. })), "{}: no X is announced", def.name);
        assert_eq!(game.state.obj(source).counters(CounterKind::Charge), 5, "{}", def.name);
        assert_eq!(game.state.player(YOU).pool.total(), 0, "{}", def.name);
        assert!(game.state.stack.is_empty(), "{}", def.name);
    }
}

fn token_you_control(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.obj(id).token && q.controller(id) == asker.controller
}
static TAPPER: CardDef = CardDef {
    name: "Mana tapper", abilities: &[mana_ability(TAP.and(tap_x_untapped(token_you_control)), add_by(add_x), "{T}, Tap X untapped tokens you control: Add X {G}.").x_is_mana_amount()],
    ..BATTERY
};
static TOKEN: CardDef = CardDef { name: "Mana tapped token", abilities: &[], ..BATTERY };

/// "Tap X untapped tokens" (CR 107.3a, 118.3): X is announced up to the untapped tokens there are, 0 among them, never the source, which
/// {T} taps though it is a token itself; what may pay with it is not told short of what it could make.
#[test]
fn a_mana_ability_taps_as_many_permanents_as_its_x() {
    for x in [0, 2] {
        let mut game = game();
        let mut enter = |def: &'static CardDef, tapped: bool| {
            let id = put(&mut game, def, Zone::BATTLEFIELD);
            game.state.update_obj(id, |o| (o.token, o.tapped) = (true, tapped));
            id
        };
        let source = enter(&TAPPER, false);
        let tokens = [enter(&TOKEN, false), enter(&TOKEN, false)];
        enter(&TOKEN, true);
        let theirs = put(&mut game, &TOKEN, Zone::BATTLEFIELD);
        game.state.update_obj(theirs, |o| (o.token, o.controller) = (true, PlayerId(1)));
        {
            let cx = Cx { g: &mut game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
            assert!(crate::mana::available::available(&cx, YOU).covers(&mana("{G}{G}")));
        }
        act(&mut game, source); announce(&mut game, x, 2);
        if x > 0 {
            assert!(matches!(game.pending().map(|r| &r.kind), Some(RequestKind::ChooseCards { purpose: Purpose::TapToPay, cards, .. }) if cards[..] == tokens), "{:?}", game.pending());
            answer(&mut game, Answer::Cards(tokens.to_vec()));
            finish_cost_order(&mut game);
        }
        assert_eq!(game.state.player(YOU).pool.get(Mana::G), x, "{:?}", game.pending());
        assert!(game.state.obj(source).tapped && !game.state.obj(theirs).tapped);
        assert!(tokens.iter().all(|&t| game.state.obj(t).tapped == (x == 2)));
    }
}
