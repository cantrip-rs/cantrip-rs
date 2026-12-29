//! Taking back a mana ability whose effect asks which mana it adds as it resolves (`cantrip_engine::undo`, #3386), as the
//! host drives it: each answer noted before it is given and tracked after. The answer to the effect's question redoes the
//! activation from its start, and the record of the activation, made before its effect (CR 605.3a), is made again - not a
//! new one - so the activation is over and judged with as many records as it had while it asked.

use cantrip_engine::undo::Undo;
use cantrip_engine::*;

const YOU: PlayerId = PlayerId(0);

/// "Add {U} or {R}", asked as the ability resolves (a question of mana types, as Reflecting Pool's); `DRAWS`, then draw a
/// card, which no take-back may undo.
fn add_blue_or_red<const DRAWS: bool>(g: &mut dyn cantrip_api::Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    let types = [Mana::U, Mana::R];
    let ask = RequestKind::ChooseModes {
        source: asker.source,
        modes: types.iter().copied().map(Label::ManaType).collect(),
        eligible: vec![0, 1],
        count: 1,
        at_most: 0,
        affordable: Vec::new(),
        additional_cost: false,
        repeat: false,
        pawprints: Vec::new(),
    };
    let Answer::Modes(chosen) = g.ask(asker.controller, ask)? else { return Ok(()) };
    g.add_mana(asker.controller, types[usize::from(chosen[0])], 1);
    if DRAWS {
        g.draw(asker.controller, 1);
    }
    Ok(())
}

static LAND: CardDef = CardDef { name: "Undo test land", types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };
static ASKS: CardDef =
    CardDef { name: "Undo test asking land", abilities: &[mana_ability(TAP, add_by(add_blue_or_red::<false>), "{T}: Add {U} or {R}.")], ..LAND };
static ASKS_AND_DRAWS: CardDef = CardDef {
    name: "Undo test drawing land",
    abilities: &[mana_ability(TAP, add_by(add_blue_or_red::<true>), "{T}: Add {U} or {R}. Draw a card.")],
    ..LAND
};

/// A game at YOU's main-phase priority with `def` on the battlefield.
fn table(def: &'static CardDef) -> (Game, ObjectId) {
    let cards = Box::leak(Box::new(CardTable::new([&LAND, def])));
    let mut g = Game::new(cards, &Setup { decks: vec![vec![cards.id_of(&LAND); 20]; 2], ..Default::default() });
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    g.state.update_turn(|t| {
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    g.state.frame_push(Frame::new(FrameKind::Priority));
    let source = g.state.push_obj(Obj::new(cards.id_of(def), YOU, Zone::BATTLEFIELD));
    g.state.zone_push(Zone::BATTLEFIELD, source);
    g.run();
    (g, source)
}

fn tap(g: &Game, source: ObjectId) -> Answer {
    let RequestKind::Priority { options } = &g.pending().expect("a question").kind else { panic!("priority") };
    Answer::Act(Action::of(options.iter().find(|o| o.source == Some(source)).expect("its mana ability")))
}

/// Gives `answer` to the question pending as the host does, and whether the undo kept it (followed or taken back-able).
fn give(g: &mut Game, undo: &mut Undo<()>, answer: Answer) -> bool {
    let request = g.pending().expect("a question").clone();
    let before = Undo::<()>::before(g, YOU, &answer);
    let kept = before.is_mana().then_some(());
    g.answer(request.id, YOU, answer).expect("a legal answer");
    g.run();
    undo.track(g, before, kept)
}

#[test]
fn a_mana_ability_whose_effect_asks_its_type_is_taken_back_with_its_answer() {
    let (mut g, source) = table(&ASKS);
    let mut undo = Undo::<()>::default();
    let activate = tap(&g, source);
    assert!(give(&mut g, &mut undo, activate), "the activation is followed into its question");
    assert!(matches!(g.pending().expect("a question").kind, RequestKind::ChooseModes { .. }));
    assert_eq!(undo.offered(YOU), None, "nothing is offered while it asks");
    assert!(give(&mut g, &mut undo, Answer::Modes(vec![1])), "answered, it is over and may be taken back");
    assert_eq!(undo.offered(YOU), Some(source));
    assert_eq!(g.state.player(YOU).pool.get(Mana::R), 1);
    assert!(undo.take_back(&mut g, YOU).is_some());
    assert!(!g.state.obj(source).tapped);
    assert_eq!(g.state.player(YOU).pool.get(Mana::R), 0);
    // The answer went with it: tapped again, it asks again.
    let again = tap(&g, source);
    assert!(give(&mut g, &mut undo, again));
    assert!(matches!(g.pending().expect("a question").kind, RequestKind::ChooseModes { .. }));
}

/// "Add {C}" and a poison counter for its controller: what a painland or Ancient Tomb gives under Phyrexian Unlife at 0 or
/// less life, its damage dealt as poison counters (CR 120.3b).
fn add_colorless_and_poison(g: &mut dyn cantrip_api::Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    g.add_mana(asker.controller, Mana::C, 1);
    g.give_poison(asker.controller, 1);
    Ok(())
}

static POISONS: CardDef = CardDef {
    name: "Undo test poisoning land",
    abilities: &[mana_ability(TAP, add_by(add_colorless_and_poison), "{T}: Add {C}. You get a poison counter.")],
    ..LAND
};

/// Counters a mana ability puts on its controller are taken back with it, as the life it loses is: the record of them
/// (`Event::PlayerCountersPut`) is part of what a mana ability does.
#[test]
fn a_mana_ability_that_gives_its_controller_poison_is_taken_back() {
    let (mut g, source) = table(&POISONS);
    let mut undo = Undo::<()>::default();
    let activate = tap(&g, source);
    assert!(give(&mut g, &mut undo, activate));
    assert_eq!(g.state.player(YOU).poison(), 1);
    assert!(g.log.iter().any(|r| matches!(r.event, Event::PlayerCountersPut { player: YOU, kind: PlayerCounter::Poison, amount: 1, .. })));
    assert_eq!(undo.offered(YOU), Some(source));
    assert!(undo.take_back(&mut g, YOU).is_some());
    assert!(!g.state.obj(source).tapped);
    assert_eq!(g.state.player(YOU).poison(), 0);
    assert_eq!(g.state.player(YOU).pool.get(Mana::C), 0);
}

/// "{T}: Add {G}. You get {E}." and, needing no {T}, "Pay {E}: Add {U}."
fn add_green_and_energy(g: &mut dyn cantrip_api::Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    g.add_mana(asker.controller, Mana::G, 1);
    g.change_energy(asker.controller, 1);
    Ok(())
}

static PAYS_ENERGY: CardDef = CardDef {
    name: "Undo test energy land",
    abilities: &[
        mana_ability(TAP, add_by(add_green_and_energy), "{T}: Add {G}. You get {E}."),
        mana_ability(energy(1), add(Mana::U), "Pay {E}: Add {U}."),
    ],
    ..LAND
};

/// Energy a mana ability's cost paid is taken back with it (CR 107.14), as life paid is: the record of it
/// (`Event::PlayerCountersRemoved`) is part of what a mana ability does.
#[test]
fn a_mana_ability_that_paid_energy_is_taken_back() {
    let (mut g, source) = table(&PAYS_ENERGY);
    let mut undo = Undo::<()>::default();
    let gets = tap(&g, source);
    assert!(give(&mut g, &mut undo, gets));
    assert_eq!(g.state.player(YOU).energy(), 1);
    let pays = tap(&g, source);
    assert!(give(&mut g, &mut undo, pays));
    assert_eq!((g.state.player(YOU).energy(), g.state.player(YOU).pool.get(Mana::U)), (0, 1));
    assert!(g.log.iter().any(|r| matches!(r.event, Event::PlayerCountersRemoved { player: YOU, kind: PlayerCounter::Energy, amount: 1, total: 0 })));
    assert_eq!(undo.offered(YOU), Some(source));
    assert!(undo.take_back(&mut g, YOU).is_some());
    assert_eq!((g.state.player(YOU).energy(), g.state.player(YOU).pool.get(Mana::U)), (1, 0));
}

#[test]
fn a_mana_ability_that_asks_and_then_draws_is_not_taken_back() {
    let (mut g, source) = table(&ASKS_AND_DRAWS);
    let mut undo = Undo::<()>::default();
    let hand = g.state.zone(Zone::hand(YOU)).len();
    let activate = tap(&g, source);
    assert!(give(&mut g, &mut undo, activate));
    assert!(!give(&mut g, &mut undo, Answer::Modes(vec![0])), "a draw is past taking back");
    assert_eq!(undo.offered(YOU), None);
    assert_eq!(g.state.zone(Zone::hand(YOU)).len(), hand + 1);
}
