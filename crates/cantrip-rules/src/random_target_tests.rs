//! An activated ability with a "target chosen at random" (`TargetSpec::at_random`, CR 115.1, 601.2c by way of 602.2b), over
//! test cards: the game chooses among the legal targets as the ability is activated, before its costs are paid, and asks no
//! player; the activation can't be taken back once it has (CR 734.1); and the target is one like any other after that,
//! judged again on resolution (CR 608.2b) and changed by the choice of a player (CR 115.7d, 707.10c). The printed case is
//! Goblin Test Pilot.
use crate::actions::priority_options;
use crate::{Cx, Game, Setup};
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

const CREATURE: TypeSet = TypeSet::of(&[CardType::Creature]);

static LAND: CardDef = CardDef {
    name: "Random Target Test Land",
    has_cost: false,
    types: TypeSet::of(&[CardType::Land]),
    abilities: &[mana_ability(TAP, add(Mana::C), "{T}: Add {C}.")],
    ..CardDef::BLANK
};

static BEAR: CardDef = CardDef { name: "Random Target Test Bear", types: CREATURE, power: Some(2), toughness: Some(2), ..CardDef::BLANK };

static HEXPROOF_BEAR: CardDef = CardDef { name: "Random Target Test Hexproof Bear", keywords: Keywords::of(&[Keyword::Hexproof]), ..BEAR };

/// "{1}: This creature deals 2 damage to any target chosen at random." (Goblin Test Pilot's, for mana.)
static PILOT: CardDef = CardDef {
    name: "Random Target Test Pilot",
    types: CREATURE,
    power: Some(0),
    toughness: Some(3),
    abilities: &[ability(cost("{1}"), cantrip_mechanics::effects::damage_first_target::<2>, "{1}: This creature deals 2 damage to any target chosen at random.")
        .targets(&[cantrip_mechanics::targets::ANY.chosen_at_random()])],
    ..CardDef::BLANK
};

fn opposing_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if q.obj(id).zone.is(ZoneKind::Battlefield) && q.obj(id).controller != asker.controller && q.chars(id).is(CardType::Creature))
}

/// "{0}: This artifact deals 2 damage to target creature an opponent controls chosen at random."
static TURRET: CardDef = CardDef {
    name: "Random Target Test Turret",
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[ability(Cost::NONE, cantrip_mechanics::effects::damage_first_target::<2>, "{0}: This artifact deals 2 damage to target creature an opponent controls chosen at random.")
        .targets(&[target(opposing_creature).chosen_at_random()])],
    ..CardDef::BLANK
};

fn ability_on_stack(_: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Ability(_))
}

fn copy_with_new_targets(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    let ability = g.state().target(item, 0);
    g.copy_ability(ability, item.controller, true)?;
    Ok(())
}

/// A {0} instant: "Copy target activated ability. You may choose new targets for the copy."
static ECHO: CardDef = CardDef {
    name: "Random Target Test Echo",
    types: TypeSet::of(&[CardType::Instant]),
    spell: spell(&[target(ability_on_stack)], copy_with_new_targets),
    ..CardDef::BLANK
};

/// Your precombat main phase with priority, nothing anywhere.
fn game() -> Game {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&LAND, &BEAR, &HEXPROOF_BEAR, &PILOT, &TURRET, &ECHO])));
    let deck = || vec![table.id_of(&LAND); 20];
    let mut g = Game::new(table, &Setup { decks: vec![deck(), deck()], ..Default::default() });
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

fn put(g: &mut Game, def: &'static CardDef, owner: PlayerId, zone: Zone) -> ObjectId {
    let id = g.state.push_obj(Obj::new(g.cards.id_of(def), owner, zone));
    g.state.zone_push(zone, id);
    id
}

fn cx(game: &mut Game) -> Cx<'_> {
    Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

fn next(g: &mut Game) -> Request {
    g.run();
    g.pending().cloned().expect("a question")
}

fn answer(g: &mut Game, r: &Request, a: Answer) {
    g.answer(r.id, r.player, a).expect("a legal answer");
}

fn offered(g: &mut Game, source: ObjectId) -> Option<ActionOption> {
    priority_options(&mut cx(g), YOU).into_iter().find(|o| o.source == Some(source))
}

fn float(g: &mut Game) {
    g.state.add_mana(YOU, Mana::C, 1, ObjectId(0), None, ManaLasts::Step, false);
}

/// Activates the one ability of `source` with the draw fixed to its `face`-th legal target, and gives back the question after it.
fn activate(g: &mut Game, source: ObjectId, face: u8) -> Request {
    let r = next(g);
    let option = offered(g, source).expect("the ability is offered");
    assert!(option.target_candidates.is_empty(), "no player is offered a choice of targets");
    g.state.force_rolls(&[face]);
    answer(g, &r, Answer::Act(Action::of(&option)));
    let r = next(g);
    assert!(!matches!(r.kind, RequestKind::ChooseTarget { .. }), "no player is asked for the target");
    r
}

/// Pays what is asked from the pool and passes until the stack is empty.
fn pay_and_resolve(g: &mut Game, mut r: Request) {
    if let RequestKind::PayCosts { options, .. } = &r.kind {
        let confirm = options.iter().find(|o| o.kind == ActionKind::ConfirmCasting).expect("the pool pays it");
        answer(g, &r, Answer::Act(Action::of(confirm)));
        r = next(g);
    }
    while !g.state.stack.is_empty() {
        assert!(matches!(r.kind, RequestKind::Priority { .. }), "expected priority, got {:?}", r.kind);
        answer(g, &r, Answer::Pass);
        r = next(g);
    }
}

fn target_on_stack(g: &Game) -> Target {
    let item = *g.state.stack.last().expect("the ability is on the stack");
    let targets = g.state.targets(&item);
    assert_eq!(targets.len(), 1);
    targets[0]
}

fn draws(g: &Game) -> Vec<u32> {
    g.log.iter().filter_map(|e| if let Event::ChosenAtRandom { count, .. } = e.event { Some(count) } else { None }).collect()
}

/// Each legal target is one face of the die, the source itself too (Goblin Test Pilot's rulings of 2013-04-15), and a creature
/// that can't be the target is none (CR 702.11b).
#[test]
fn the_game_draws_among_every_legal_target_and_no_other() {
    let mut drawn = Vec::new();
    let mut expected = Vec::new();
    for face in 1..=4 {
        let mut g = game();
        let hexproof = put(&mut g, &HEXPROOF_BEAR, THEM, Zone::BATTLEFIELD);
        let pilot = put(&mut g, &PILOT, YOU, Zone::BATTLEFIELD);
        let bear = put(&mut g, &BEAR, THEM, Zone::BATTLEFIELD);
        float(&mut g);
        activate(&mut g, pilot, face);
        assert_eq!(draws(&g), [4], "one draw, of the four legal targets");
        let t = target_on_stack(&g);
        assert_ne!(t, Target::Object(hexproof));
        drawn.push(t);
        expected = vec![Target::Player(YOU), Target::Player(THEM), Target::Object(pilot), Target::Object(bear)];
    }
    assert_eq!(drawn, expected);
}

#[test]
fn the_target_drawn_is_dealt_the_damage() {
    let mut g = game();
    let pilot = put(&mut g, &PILOT, YOU, Zone::BATTLEFIELD);
    let bear = put(&mut g, &BEAR, THEM, Zone::BATTLEFIELD);
    float(&mut g);
    let life = [YOU, THEM].map(|p| g.state.player(p).life);
    let r = activate(&mut g, pilot, 4);
    pay_and_resolve(&mut g, r);
    assert!(!g.state.battlefield().contains(&bear), "2 damage to the 2/2");
    assert_eq!([YOU, THEM].map(|p| g.state.player(p).life), life);
}

/// The draw comes before the costs (CR 601.2c, 601.2h) and is known to all, so the activation is no longer its player's to give
/// up (CR 734.1): the payment that is still owed offers no cancel, where one with nothing drawn does.
#[test]
fn an_activation_that_has_drawn_its_target_is_not_taken_back() {
    let cancels = |r: &Request| match &r.kind {
        RequestKind::PayCosts { options, .. } => options.iter().any(|o| o.kind == ActionKind::CancelCasting),
        other => panic!("the cost is still owed: {other:?}"),
    };
    let mut g = game();
    let pilot = put(&mut g, &PILOT, YOU, Zone::BATTLEFIELD);
    put(&mut g, &LAND, YOU, Zone::BATTLEFIELD);
    let r = activate(&mut g, pilot, 2);
    assert_eq!(draws(&g), [3], "drawn before the mana is paid");
    assert_eq!(target_on_stack(&g), Target::Player(THEM));
    assert!(!cancels(&r), "no cancel once the target is known");
}

/// The draw is part of the game's history: going back and on again gives the same target.
#[test]
fn going_back_over_the_activation_draws_the_same_target() {
    let mut g = game();
    let pilot = put(&mut g, &PILOT, YOU, Zone::BATTLEFIELD);
    put(&mut g, &BEAR, THEM, Zone::BATTLEFIELD);
    float(&mut g);
    next(&mut g);
    let before = g.at;
    activate(&mut g, pilot, 3);
    let after = g.at;
    let drawn = target_on_stack(&g);
    g.goto(before);
    assert!(g.state.stack.is_empty() && draws(&g).is_empty());
    g.goto(after);
    assert_eq!(target_on_stack(&g), drawn);
    assert_eq!(draws(&g), [4]);
}

/// With no legal target the ability can't be activated (CR 601.2c by way of 602.2b); a lone one is the target with nothing drawn.
#[test]
fn it_is_offered_only_with_a_legal_target() {
    let mut g = game();
    let turret = put(&mut g, &TURRET, YOU, Zone::BATTLEFIELD);
    put(&mut g, &BEAR, YOU, Zone::BATTLEFIELD);
    put(&mut g, &HEXPROOF_BEAR, THEM, Zone::BATTLEFIELD);
    assert!(offered(&mut g, turret).is_none(), "no creature of theirs can be the target");
    let bear = put(&mut g, &BEAR, THEM, Zone::BATTLEFIELD);
    let r = activate(&mut g, turret, 1);
    assert_eq!(target_on_stack(&g), Target::Object(bear));
    assert!(draws(&g).is_empty(), "one legal target: nothing to draw");
    pay_and_resolve(&mut g, r);
    assert!(!g.state.battlefield().contains(&bear));
}

/// It is a target like any other (CR 608.2b): gone by the time the ability resolves, nothing is drawn anew.
#[test]
fn a_target_gone_in_response_is_not_drawn_again() {
    let mut g = game();
    let pilot = put(&mut g, &PILOT, YOU, Zone::BATTLEFIELD);
    let bear = put(&mut g, &BEAR, THEM, Zone::BATTLEFIELD);
    float(&mut g);
    let life = [YOU, THEM].map(|p| g.state.player(p).life);
    let mut r = activate(&mut g, pilot, 4);
    if let RequestKind::PayCosts { options, .. } = &r.kind {
        let confirm = options.iter().find(|o| o.kind == ActionKind::ConfirmCasting).expect("the pool pays it");
        answer(&mut g, &r, Answer::Act(Action::of(confirm)));
        r = next(&mut g);
    }
    assert_eq!(target_on_stack(&g), Target::Object(bear));
    crate::ops::move_to(&mut cx(&mut g), bear, Zone::graveyard(THEM));
    pay_and_resolve(&mut g, r);
    assert_eq!([YOU, THEM].map(|p| g.state.player(p).life), life);
    assert_eq!(g.state.obj(pilot).damage, 0);
    assert_eq!(draws(&g), [4], "one draw in all");
}

/// "You may choose new targets for the copy" (CR 707.10c): the player's choice among the legal targets, not a draw.
#[test]
fn a_copys_new_target_is_chosen_by_its_player() {
    let mut g = game();
    let pilot = put(&mut g, &PILOT, YOU, Zone::BATTLEFIELD);
    let bear = put(&mut g, &BEAR, THEM, Zone::BATTLEFIELD);
    let echo = put(&mut g, &ECHO, YOU, Zone::hand(YOU));
    float(&mut g);
    let life = g.state.player(THEM).life;
    let mut r = activate(&mut g, pilot, 2);
    if let RequestKind::PayCosts { options, .. } = &r.kind {
        let confirm = options.iter().find(|o| o.kind == ActionKind::ConfirmCasting).expect("the pool pays it");
        answer(&mut g, &r, Answer::Act(Action::of(confirm)));
        r = next(&mut g);
    }
    let on_stack = Target::Ability(g.state.stack.last().unwrap().serial);
    let option = offered(&mut g, echo).expect("a {0} instant");
    answer(&mut g, &r, Answer::Act(Action { targets: vec![on_stack], ..Action::of(&option) }));
    r = next(&mut g);
    if let RequestKind::PayCosts { options, .. } = &r.kind {
        let confirm = options.iter().find(|o| o.kind == ActionKind::ConfirmCasting).expect("nothing to pay");
        answer(&mut g, &r, Answer::Act(Action::of(confirm)));
        r = next(&mut g);
    }
    while matches!(r.kind, RequestKind::Priority { .. }) {
        answer(&mut g, &r, Answer::Pass);
        r = next(&mut g);
    }
    let RequestKind::ChooseTarget { candidates, .. } = &r.kind else { panic!("the copy's target is asked: {:?}", r.kind) };
    assert!(candidates.contains(&Target::Object(bear)));
    answer(&mut g, &r, Answer::Targets(vec![Target::Object(bear)]));
    r = next(&mut g);
    pay_and_resolve(&mut g, r);
    assert!(!g.state.battlefield().contains(&bear), "the copy: 2 to the creature chosen");
    assert_eq!(g.state.player(THEM).life, life - 2, "the ability: 2 to the player drawn");
    assert_eq!(draws(&g), [4], "one draw in all");
}
