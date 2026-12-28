//! "A player faces a dilemma whenever they choose one or more modes for a spell or ability" (CR 700.17, 601.2b, 603.3c):
//! choosing modes is an event "whenever you face a dilemma" triggers on, for the player who chose them; choosing none,
//! and a copy (CR 700.2g), is no dilemma. The count of them this turn is asked of the history with the same predicate.
use crate::actions::priority_options;
use crate::{Cx, Game, Setup};
use cantrip_api::*;
use cantrip_mechanics::history::faced_a_dilemma;
use cantrip_mechanics::triggers::{self, THIS_ENTERS};
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

static FILLER: CardDef = CardDef { name: "Dilemma Filler", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

fn noop(_: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> {
    Ok(())
}

static MODES: ModalDef = modes(&[mode(noop, "First mode."), mode(noop, "Second mode.")]);
static UP_TO_TWO: ModalDef = MODES.choose(0, 2);

static WATCHER: CardDef = CardDef {
    name: "Dilemma Watcher",
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[triggered(triggers::YOU_FACE_A_DILEMMA, noop, "Whenever you face a dilemma, nothing happens.")],
    ..CardDef::BLANK
};

static MODAL_SPELL: CardDef = CardDef {
    name: "Dilemma Spell",
    cost: ManaCost::ZERO,
    has_cost: true,
    types: TypeSet::of(&[CardType::Instant]),
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODES),
    ..CardDef::BLANK
};

static UP_TO_SPELL: CardDef = CardDef {
    name: "Dilemma Up To Spell",
    cost: ManaCost::ZERO,
    has_cost: true,
    types: TypeSet::of(&[CardType::Instant]),
    spell: Some(SpellDef::MODAL),
    modal: Some(&UP_TO_TWO),
    ..CardDef::BLANK
};

static MODAL_ETB: CardDef = CardDef {
    name: "Dilemma Creature",
    cost: ManaCost::ZERO,
    has_cost: true,
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    abilities: &[modal_triggered(THIS_ENTERS, &MODES, "When this creature enters, choose one — First mode; or Second mode.")],
    ..CardDef::BLANK
};

fn a_player(_: &dyn Query, _: &Asker, target: Target) -> bool {
    matches!(target, Target::Player(_))
}

fn a_different_player(q: &dyn Query, asker: &Asker, target: Target) -> bool {
    a_player(q, asker, target) && !q.chosen_targets().contains(&target)
}

static EACH_A_DIFFERENT_PLAYER: ModalDef =
    modes(&[mode(noop, "First mode.").targets(&[target(a_player)]), mode(noop, "Second mode.").targets(&[target(a_different_player)])]).choose(1, 2);

static TARGETING_ETB: CardDef = CardDef {
    name: "Dilemma Hothead",
    cost: ManaCost::ZERO,
    has_cost: true,
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    abilities: &[modal_triggered(THIS_ENTERS, &EACH_A_DIFFERENT_PLAYER, "When this creature enters, choose one or both. Each mode must target a different player.")],
    ..CardDef::BLANK
};

static CHOOSE_BOTH: Question = Question::new("ChooseModes", "choose both?", "", "Choose both", "Choose none");

/// Both modes could be chosen: each needs a player of its own (CR 700.2a).
fn two_players(q: &dyn Query, asker: &Asker, _: u8) -> bool {
    q.state().seats().filter(|&player| q.can_target(asker, Target::Player(player))).count() >= 2
}

static BOTH_OR_NEITHER: ModalDef = EACH_A_DIFFERENT_PLAYER.choose(2, 2).may(&CHOOSE_BOTH).allowed(two_players);

static MAY_ETB: CardDef = CardDef {
    name: "Dilemma May",
    abilities: &[modal_triggered(THIS_ENTERS, &BOTH_OR_NEITHER, "When this creature enters, you may choose two. Each mode must target a different player.")],
    ..TARGETING_ETB
};

static HEXPROOF: CardDef = CardDef {
    name: "Dilemma Leyline",
    types: TypeSet::of(&[CardType::Enchantment]),
    player_keywords: &[cantrip_mechanics::statics::YOU_HAVE_HEXPROOF],
    ..CardDef::BLANK
};

fn game() -> Game {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, &WATCHER, &MODAL_SPELL, &UP_TO_SPELL, &MODAL_ETB, &TARGETING_ETB, &MAY_ETB, &HEXPROOF])));
    let deck = || vec![table.id_of(&FILLER); 20];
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

fn cx(g: &mut Game) -> Cx<'_> {
    Cx { g, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

fn put(g: &mut Game, def: &'static CardDef, owner: PlayerId, zone: Zone) -> ObjectId {
    let id = g.state.push_obj(Obj::new(g.cards.id_of(def), owner, zone));
    g.state.zone_push(zone, id);
    id
}

fn next(g: &mut Game) -> Request {
    g.run();
    g.pending().cloned().expect("a question")
}

fn answer(g: &mut Game, r: &Request, a: Answer) {
    g.answer(r.id, r.player, a).expect("a legal answer");
}

/// Casts `spell` and chooses `modes` for it, confirming the casting if asked: the next priority.
fn cast(g: &mut Game, spell: ObjectId, modes: Vec<u8>) -> Request {
    let option = priority_options(&mut cx(g), YOU)
        .into_iter()
        .find(|o| o.kind == ActionKind::CastSpell && o.source == Some(spell))
        .expect("the spell is offered");
    let r = next(g);
    answer(g, &r, Answer::Act(Action::of(&option)));
    if !modes.is_empty() {
        let r = next(g);
        assert!(matches!(r.kind, RequestKind::ChooseModes { .. }), "expected the modes, got {:?}", r.kind);
        answer(g, &r, Answer::Modes(modes));
    }
    until_priority(g)
}

fn until_priority(g: &mut Game) -> Request {
    let mut r = next(g);
    if let RequestKind::PayCosts { options, .. } = &r.kind {
        let confirm = options.iter().find(|o| o.kind == ActionKind::ConfirmCasting).expect("confirm casting");
        answer(g, &r, Answer::Act(Action::of(confirm)));
        r = next(g);
    }
    assert!(matches!(r.kind, RequestKind::Priority { .. }), "expected priority, got {:?}", r.kind);
    r
}

/// Captain Benjamin Sisko's question: how many dilemmas `player` faced this turn.
fn dilemmas(g: &Game, player: PlayerId) -> usize {
    Query::history(g).this_turn().iter().filter(|r| faced_a_dilemma(&r.event) == Some(player)).count()
}

/// The "whenever you face a dilemma" abilities of `watcher` on the stack or waiting to be put there.
fn fired(g: &Game, watcher: ObjectId) -> usize {
    g.state.stack.iter().filter(|i| i.object == watcher).count() + g.state.triggers.iter().filter(|t| t.source == watcher).count()
}

#[test]
fn choosing_a_spells_modes_is_a_dilemma_for_its_caster_alone() {
    let mut g = game();
    let mine = put(&mut g, &WATCHER, YOU, Zone::BATTLEFIELD);
    let theirs = put(&mut g, &WATCHER, THEM, Zone::BATTLEFIELD);
    let spell = put(&mut g, &MODAL_SPELL, YOU, Zone::hand(YOU));
    cast(&mut g, spell, vec![0]);
    assert_eq!(fired(&g, mine), 1, "the caster faced a dilemma");
    assert_eq!(fired(&g, theirs), 0, "the opponent faced none");
    assert_eq!((dilemmas(&g, YOU), dilemmas(&g, THEM)), (1, 0));
}

#[test]
fn choosing_a_triggered_abilitys_mode_is_a_dilemma() {
    let mut g = game();
    let mine = put(&mut g, &WATCHER, YOU, Zone::BATTLEFIELD);
    let creature = put(&mut g, &MODAL_ETB, YOU, Zone::hand(YOU));
    cast(&mut g, creature, vec![]);
    for _ in 0..2 {
        let r = next(&mut g);
        answer(&mut g, &r, Answer::Pass);
    }
    let r = next(&mut g);
    assert!(matches!(r.kind, RequestKind::ChooseModes { .. }), "expected the trigger's mode, got {:?}", r.kind);
    answer(&mut g, &r, Answer::Modes(vec![1]));
    until_priority(&mut g);
    assert_eq!(fired(&g, mine), 1, "the enter trigger's mode was a dilemma");
    assert_eq!(dilemmas(&g, YOU), 1);
}

#[test]
fn choosing_no_mode_is_no_dilemma() {
    let mut g = game();
    let mine = put(&mut g, &WATCHER, YOU, Zone::BATTLEFIELD);
    let spell = put(&mut g, &UP_TO_SPELL, YOU, Zone::hand(YOU));
    let r = priority_options(&mut cx(&mut g), YOU)
        .into_iter()
        .find(|o| o.kind == ActionKind::CastSpell && o.source == Some(spell))
        .expect("the spell is offered");
    let p = next(&mut g);
    answer(&mut g, &p, Answer::Act(Action::of(&r)));
    let ask = next(&mut g);
    assert!(matches!(ask.kind, RequestKind::ChooseModes { .. }), "expected the modes, got {:?}", ask.kind);
    answer(&mut g, &ask, Answer::Modes(vec![]));
    until_priority(&mut g);
    assert!(g.log.iter().any(|r| matches!(r.event, Event::ModesChosen { player: YOU, modes: 0, .. })), "the choice of none is in the history");
    assert_eq!(fired(&g, mine), 0, "no mode chosen, no dilemma");
    assert_eq!(dilemmas(&g, YOU), 0);
}

#[test]
fn a_copy_chooses_no_modes_and_faces_no_dilemma() {
    let mut g = game();
    let mine = put(&mut g, &WATCHER, YOU, Zone::BATTLEFIELD);
    let spell = put(&mut g, &MODAL_SPELL, YOU, Zone::hand(YOU));
    cast(&mut g, spell, vec![1]);
    assert_eq!((fired(&g, mine), dilemmas(&g, YOU)), (1, 1));
    let cast = g.state.stack.iter().find(|i| i.kind == StackKind::Spell).expect("the spell is on the stack").object;
    let copy = crate::ops::copy_spell(&mut cx(&mut g), cast, YOU, false).expect("nothing is asked").expect("a copy");
    assert_eq!(g.state.stack.iter().find(|i| i.object == copy).map(|i| i.modes), Some(MODES.with(0, 1)), "the copy copied the mode");
    assert_eq!((fired(&g, mine), dilemmas(&g, YOU)), (1, 1), "the copy faced no dilemma");
}

/// The filter of a later mode's target reads what the modes before it chose for a triggered ability as for a spell (CR 601.2c, 603.3d):
/// "each mode must target a different player" leaves the second mode the player the first did not take.
#[test]
fn a_triggered_abilitys_later_mode_reads_the_targets_of_the_modes_before_it() {
    let mut g = game();
    let creature = put(&mut g, &TARGETING_ETB, YOU, Zone::hand(YOU));
    cast(&mut g, creature, vec![]);
    for _ in 0..2 {
        let r = next(&mut g);
        answer(&mut g, &r, Answer::Pass);
    }
    let r = next(&mut g);
    answer(&mut g, &r, Answer::Modes(vec![0, 1]));
    let r = next(&mut g);
    assert!(matches!(&r.kind, RequestKind::ChooseTarget { candidates, .. } if candidates.len() == 2), "either player for the first mode, got {:?}", r.kind);
    answer(&mut g, &r, Answer::Targets(vec![Target::Player(THEM)]));
    until_priority(&mut g);
    let item = g.state.stack.last().expect("the ability is on the stack");
    assert_eq!(g.state.targets(item), &[Target::Player(THEM), Target::Player(YOU)]);
}

/// Casts `MAY_ETB` and resolves it: the next question.
fn may_etb(g: &mut Game) -> (ObjectId, Request) {
    let creature = put(g, &MAY_ETB, YOU, Zone::hand(YOU));
    cast(g, creature, vec![]);
    for _ in 0..2 {
        let r = next(g);
        answer(g, &r, Answer::Pass);
    }
    let r = next(g);
    (creature, r)
}

/// "You may choose two" (CR 603.3c, 700.2b, Shadrix Silverquill's ruling): two modes, never one.
#[test]
fn a_triggered_ability_that_may_choose_two_chooses_two_and_never_one() {
    let mut g = game();
    let mine = put(&mut g, &WATCHER, YOU, Zone::BATTLEFIELD);
    let (_, r) = may_etb(&mut g);
    assert!(matches!(r.kind, RequestKind::May { purpose: Purpose::Ask(q), .. } if *q == CHOOSE_BOTH), "whether it chooses, got {:?}", r.kind);
    answer(&mut g, &r, Answer::Yes);
    // As many modes as it chooses is no choice: the targets are next.
    let r = next(&mut g);
    assert!(matches!(&r.kind, RequestKind::ChooseTarget { candidates, .. } if candidates.len() == 2), "the first mode's target, got {:?}", r.kind);
    answer(&mut g, &r, Answer::Targets(vec![Target::Player(YOU)]));
    until_priority(&mut g);
    assert_eq!((fired(&g, mine), dilemmas(&g, YOU)), (1, 1));
}

/// With none chosen it is removed from the stack (CR 603.3c), and no dilemma was faced.
#[test]
fn a_triggered_ability_that_may_choose_two_and_chooses_none_is_removed() {
    let mut g = game();
    let mine = put(&mut g, &WATCHER, YOU, Zone::BATTLEFIELD);
    let (creature, r) = may_etb(&mut g);
    answer(&mut g, &r, Answer::No);
    until_priority(&mut g);
    assert_eq!((fired(&g, creature), fired(&g, mine), dilemmas(&g, YOU)), (0, 0, 0));
}

/// Two modes with a different player each can't be chosen with one player to target (CR 700.2a): nothing is asked.
#[test]
fn a_triggered_ability_that_may_choose_two_is_removed_unasked_with_one_player_to_target() {
    let mut g = game();
    put(&mut g, &HEXPROOF, THEM, Zone::BATTLEFIELD);
    let (creature, r) = may_etb(&mut g);
    assert!(matches!(r.kind, RequestKind::Priority { .. }), "expected priority, got {:?}", r.kind);
    assert_eq!((fired(&g, creature), dilemmas(&g, YOU)), (0, 0));
}
