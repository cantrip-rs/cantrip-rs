//! A creature type or a player chosen in secret and revealed as a cost (`Kept::SecretSubtype`, `pay::source::REVEAL_SECRET_TYPE`; CR 118.3,
//! 400.7, 601.2h, 607.2d, 608.2h), over a test permanent shaped as A Killer Among Us is: "Secretly choose Human, Merfolk, or Goblin" and
//! "Sacrifice this, Reveal the creature type you chose: Note the type revealed". No card in content has one yet, so no scenario
//! can hold this: A Killer Among Us's own will.
//!
//! The type is kept for the player who chose it, and a later choice of the same ability replaces it. Only that player can
//! reveal it, and only while the permanent is the one that chose it: one another player has gained control of, or that chose
//! nothing, offers no such ability. Paying the cost puts the type on the ability on the stack, where all can see it, before the
//! permanent is sacrificed, so the ability resolves with the type of a permanent that is gone (CR 608.2h). Each permanent keeps
//! its own (the card's ruling), and every answer is round-tripped by `Game::verify`.

use crate::actions::payable_options;
use crate::{Cx, Game, Setup};
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};
use std::cell::Cell;

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

thread_local! {
    /// What the last resolved reveal ability read as the revealed type.
    static NOTED: Cell<Option<Subtype>> = const { Cell::new(None) };
    /// The same of the revealed player.
    static NOTED_PLAYER: Cell<Option<PlayerId>> = const { Cell::new(None) };
}

static FILLER: CardDef = CardDef { name: "Secret Choice Test Filler", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

const AMONG: [Subtype; 3] = [Subtype::Human, Subtype::Merfolk, Subtype::Goblin];

/// "Secretly choose Human, Merfolk, or Goblin."
fn choose_in_secret(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    let ask = RequestKind::ChooseSubtype { source: item.object, choices: AMONG.to_vec(), purpose: WordUse::Chosen };
    let Answer::Subtype(chosen) = g.ask(item.controller, ask)? else { unreachable!("a subtype") };
    let by = g.linked(item);
    g.remember_secret_subtype(by, chosen, AMONG, item.controller);
    Ok(())
}

/// "Note the type revealed."
fn note_the_type(_: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    NOTED.with(|n| n.set(item.announced_type()));
    Ok(())
}

/// "Note the player revealed."
fn note_the_player(_: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    NOTED_PLAYER.with(|n| n.set(item.revealed_player()));
    Ok(())
}

/// Keeps a player chosen in secret as it enters.
static WATCHER: CardDef = CardDef {
    name: "Secret Choice Test Watcher",
    cost: ManaCost::ZERO,
    has_cost: true,
    types: TypeSet::of(&[CardType::Enchantment]),
    abilities: &[ability(SACRIFICE_THIS.and(REVEAL_SECRET_PLAYER), note_the_player, "Sacrifice this enchantment, Reveal the player you chose: Note them.")],
    ..CardDef::BLANK
};

/// "Secretly choose an opponent", as an ability resolves.
fn choose_an_opponent_in_secret(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    let opponent = g.state().opponents(item.controller).next().expect("an opponent");
    let by = g.linked(item);
    g.remember_secret_player(by, opponent, item.controller);
    Ok(())
}

/// Keeps a player chosen in secret as an ability of it resolves.
static STALKER: CardDef = CardDef {
    name: "Secret Choice Test Stalker",
    cost: ManaCost::ZERO,
    has_cost: true,
    types: TypeSet::of(&[CardType::Enchantment]),
    abilities: &[
        ability(cost("{0}"), choose_an_opponent_in_secret, "{0}: Secretly choose an opponent."),
        ability(REVEAL_SECRET_PLAYER, note_the_player, "Reveal the player you chose: Note them."),
        ability(cost("{0}").and(SACRIFICE_THIS), choose_an_opponent_in_secret, "{0}, Sacrifice this enchantment: Secretly choose an opponent."),
    ],
    ..CardDef::BLANK
};

/// Watcher under YOU, for which `chosen` was chosen in secret as it entered, or nobody.
fn watcher(g: &mut Game, chosen: Option<PlayerId>) -> ObjectId {
    let id = chooser(g);
    let card = g.cards.id_of(&WATCHER);
    let made = cantrip_state::Entered { secret_player: chosen.map(|p| (p, YOU)), ..Default::default() };
    let choices = <cantrip_state::Choices as cantrip_state::ChoiceRecord>::entered(g.cards.linked_card(card), made);
    g.state.update_obj(id, |o| {
        o.card = card;
        o.marks.choices = choices;
    });
    id
}

const CHOOSE: u8 = 0;
const REVEAL: u8 = 1;
const REVEAL_FOR_MANA: u8 = 2;

static CHOOSER: CardDef = CardDef {
    name: "Secret Choice Test Chooser",
    cost: ManaCost::ZERO,
    has_cost: true,
    types: TypeSet::of(&[CardType::Enchantment]),
    abilities: &[
        ability(cost("{0}"), choose_in_secret, "{0}: Secretly choose Human, Merfolk, or Goblin."),
        ability(SACRIFICE_THIS.and(REVEAL_SECRET_TYPE), note_the_type, "Sacrifice this enchantment, Reveal the creature type you chose: Note it."),
        ability(cost("{0}").and(REVEAL_SECRET_TYPE), note_the_type, "{0}, Reveal the creature type you chose: Note it."),
    ],
    ..CardDef::BLANK
};

fn game() -> Game {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, &CHOOSER, &WATCHER, &STALKER])));
    let deck = || vec![table.id_of(&FILLER); 20];
    let mut g = Game::new(table, &Setup { decks: vec![deck(), deck()], ..Default::default() });
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    g.state.update_turn(|t| {
        t.number = 3;
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    g.state.frame_push(Frame::new(FrameKind::Priority));
    g.verify = true;
    NOTED.with(|n| n.set(None));
    g
}

fn chooser(g: &mut Game) -> ObjectId {
    let mut obj = Obj::new(g.cards.id_of(&CHOOSER), YOU, Zone::BATTLEFIELD);
    obj.timestamp = g.state.timestamp();
    let id = g.state.push_obj(obj);
    g.state.zone_push(Zone::BATTLEFIELD, id);
    id
}

fn cx(game: &mut Game) -> Cx<'_> {
    Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

fn next(g: &mut Game) -> Request {
    g.run();
    g.pending().cloned().expect("a question")
}

fn pay(g: &mut Game) {
    loop {
        let r = next(g);
        let RequestKind::PayCosts { options, .. } = &r.kind else { break };
        let pay = options.iter().find(|o| matches!(o.kind, ActionKind::ConfirmCasting | ActionKind::AssignMana)).expect("it costs nothing").clone();
        g.answer(r.id, r.player, Answer::Act(Action::of(&pay))).expect("a legal answer");
    }
}

/// Passes until the stack is empty again, answering a subtype question with `answer`.
fn resolve(g: &mut Game, answer: Subtype) {
    loop {
        let r = next(g);
        match &r.kind {
            RequestKind::Priority { .. } if g.state.stack.is_empty() && g.state.triggers.is_empty() && r.player == YOU => break,
            RequestKind::Priority { .. } => g.answer(r.id, r.player, Answer::Pass).expect("a legal answer"),
            RequestKind::ChooseSubtype { .. } => g.answer(r.id, r.player, Answer::Subtype(answer)).expect("a legal answer"),
            other => panic!("unexpected {other:?}"),
        }
    }
}

fn offered(g: &mut Game, player: PlayerId, source: ObjectId, index: u8) -> Option<ActionOption> {
    payable_options(&mut cx(g), player).into_iter().find(|o| o.kind == ActionKind::ActivateAbility && o.source == Some(source) && o.index == index)
}

/// Activates `index` of `source`, paying what is asked, and leaves the ability on the stack.
fn put_on_the_stack(g: &mut Game, source: ObjectId, index: u8) {
    let option = offered(g, YOU, source, index).expect("offered");
    let r = next(g);
    g.answer(r.id, r.player, Answer::Act(Action::of(&option))).expect("a legal answer");
    pay(g);
}

fn choose(g: &mut Game, source: ObjectId, subtype: Subtype) {
    put_on_the_stack(g, source, CHOOSE);
    resolve(g, subtype);
}

fn own(g: &Game, object: ObjectId) -> Linked {
    Linked { object, text: g.cards.linked_card(g.cards.id_of(&CHOOSER)), acquired: Acquired::OWN }
}

/// The type is kept for the player who chose it, to the ability's own text, and the chooser is recorded with it.
#[test]
fn the_type_chosen_in_secret_is_kept_with_who_chose_it() {
    let mut g = game();
    let c = chooser(&mut g);
    assert_eq!(g.state.secret_subtype(own(&g, c)), None, "nothing chosen yet");
    choose(&mut g, c, Subtype::Goblin);
    assert_eq!(g.state.secret_subtype(own(&g, c)), Some((Subtype::Goblin, YOU)));
}

/// "Secretly choose" again, by the same ability, is the permanent's choice now.
#[test]
fn a_later_choice_replaces_the_earlier_one() {
    let mut g = game();
    let c = chooser(&mut g);
    choose(&mut g, c, Subtype::Goblin);
    choose(&mut g, c, Subtype::Human);
    assert_eq!(g.state.secret_subtype(own(&g, c)), Some((Subtype::Human, YOU)));
}

/// Nothing is chosen, nothing can be revealed: the cost cannot be paid (CR 118.3).
#[test]
fn nothing_is_offered_to_reveal_before_a_choice() {
    let mut g = game();
    let c = chooser(&mut g);
    assert!(offered(&mut g, YOU, c, REVEAL).is_none());
    assert!(offered(&mut g, YOU, c, REVEAL_FOR_MANA).is_none());
    choose(&mut g, c, Subtype::Goblin);
    assert!(offered(&mut g, YOU, c, REVEAL).is_some());
    assert!(offered(&mut g, YOU, c, REVEAL_FOR_MANA).is_some());
}

/// The type is on the ability the moment the cost is paid, for all to see (CR 601.2h), before the sacrifice that follows it
/// has taken the permanent away; and the ability resolves reading it from itself (CR 608.2h, 400.7).
#[test]
fn the_revealed_type_is_on_the_ability_and_outlives_the_sacrifice() {
    let mut g = game();
    let c = chooser(&mut g);
    choose(&mut g, c, Subtype::Goblin);
    assert!(g.state.stack.is_empty(), "nothing is on the stack");
    put_on_the_stack(&mut g, c, REVEAL);
    let item = *g.state.stack.last().expect("the ability");
    assert_eq!(item.announced_type(), Some(Subtype::Goblin));
    assert!(g.state.obj(c).became.is_some(), "the sacrifice was paid too: it is another object now");
    resolve(&mut g, Subtype::Human);
    assert_eq!(NOTED.with(Cell::get), Some(Subtype::Goblin));
}

/// A reveal that is not paired with a sacrifice leaves the permanent be; the type is the one it chose.
#[test]
fn a_reveal_alone_leaves_the_permanent_and_its_choice() {
    let mut g = game();
    let c = chooser(&mut g);
    choose(&mut g, c, Subtype::Human);
    put_on_the_stack(&mut g, c, REVEAL_FOR_MANA);
    assert_eq!(g.state.stack.last().and_then(|i| i.announced_type()), Some(Subtype::Human));
    resolve(&mut g, Subtype::Goblin);
    assert_eq!(NOTED.with(Cell::get), Some(Subtype::Human));
    assert!(g.state.obj(c).became.is_none(), "not sacrificed");
    assert_eq!(g.state.secret_subtype(own(&g, c)), Some((Subtype::Human, YOU)), "revealed, still chosen");
}

/// Only the player who chose can reveal: with the permanent under another player's control it offers them nothing, and its
/// controller no longer has a choice to reveal (the card's ruling).
#[test]
fn another_player_who_gains_control_cannot_reveal() {
    let mut g = game();
    let c = chooser(&mut g);
    choose(&mut g, c, Subtype::Goblin);
    g.state.update_obj(c, |o| o.controller = THEM);
    assert!(payable_options(&mut cx(&mut g), THEM).iter().all(|o| !(o.source == Some(c) && o.index == REVEAL)), "not theirs to reveal");
    g.state.update_obj(c, |o| o.controller = YOU);
    assert!(offered(&mut g, YOU, c, REVEAL).is_some(), "theirs only for as long as they chose it");
}

/// Each permanent keeps its own choice, revealed as its own ability (the card's ruling).
#[test]
fn each_permanent_keeps_its_own_choice() {
    let mut g = game();
    let (a, b) = (chooser(&mut g), chooser(&mut g));
    choose(&mut g, a, Subtype::Goblin);
    choose(&mut g, b, Subtype::Human);
    assert_eq!(g.state.secret_subtype(own(&g, a)), Some((Subtype::Goblin, YOU)));
    assert_eq!(g.state.secret_subtype(own(&g, b)), Some((Subtype::Human, YOU)));
    put_on_the_stack(&mut g, b, REVEAL);
    resolve(&mut g, Subtype::Goblin);
    assert_eq!(NOTED.with(Cell::get), Some(Subtype::Human));
    assert_eq!(g.state.secret_subtype(own(&g, a)), Some((Subtype::Goblin, YOU)), "the other is untouched");
}

/// A player chosen in secret as the permanent entered is kept with who chose them, read as no plain choice, and told on the
/// ability whose cost reveals them (CR 601.2h), which has them when the permanent is gone (CR 608.2h).
#[test]
fn a_player_chosen_in_secret_is_revealed_on_the_ability() {
    let mut g = game();
    let w = watcher(&mut g, Some(THEM));
    let own = Linked { object: w, text: g.cards.linked_card(g.cards.id_of(&WATCHER)), acquired: Acquired::OWN };
    assert_eq!(g.state.secret_player(own), Some((THEM, YOU)));
    assert_eq!(g.state.chosen_player(own), None, "a secret is no plain choice");
    put_on_the_stack(&mut g, w, 0);
    let item = *g.state.stack.last().expect("the ability");
    assert_eq!((item.revealed_player(), item.announced_type()), (Some(THEM), None));
    resolve(&mut g, Subtype::Human);
    assert_eq!(NOTED_PLAYER.with(Cell::get), Some(THEM));
}

/// A player chosen in secret as an ability resolves (Stalking Leonin) is kept as one chosen as the permanent entered is: with who chose
/// them, read as no plain choice, theirs alone to reveal, and nothing of a permanent that is gone by then (CR 400.7, 607.2d).
#[test]
fn a_player_chosen_in_secret_as_an_ability_resolves_is_revealed_by_who_chose_them() {
    let mut g = game();
    let s = chooser(&mut g);
    let card = g.cards.id_of(&STALKER);
    g.state.update_obj(s, |o| o.card = card);
    let own = Linked { object: s, text: g.cards.linked_card(card), acquired: Acquired::OWN };
    assert!(offered(&mut g, YOU, s, 1).is_none(), "nobody chosen yet");
    put_on_the_stack(&mut g, s, 0);
    assert_eq!(g.state.secret_player(own), None, "chosen as the ability resolves");
    resolve(&mut g, Subtype::Human);
    assert_eq!((g.state.secret_player(own), g.state.chosen_player(own)), (Some((THEM, YOU)), None));
    g.state.update_obj(s, |o| o.controller = THEM);
    assert!(offered(&mut g, THEM, s, 1).is_none(), "not theirs to reveal");
    g.state.update_obj(s, |o| o.controller = YOU);
    put_on_the_stack(&mut g, s, 1);
    resolve(&mut g, Subtype::Human);
    assert_eq!(NOTED_PLAYER.with(Cell::get), Some(THEM));
    put_on_the_stack(&mut g, s, 2);
    resolve(&mut g, Subtype::Human);
    let gone = g.state.obj(s).became.expect("sacrificed");
    assert_eq!(g.state.secret_player(Linked { object: gone, ..own }), None, "the card in the graveyard keeps nothing");
}

/// With nobody chosen, or chosen by another player, the cost can't be paid (Guardian Archon's ruling, CR 118.3).
#[test]
fn a_player_is_revealed_only_by_who_chose_them() {
    let mut g = game();
    let nobody = watcher(&mut g, None);
    assert!(offered(&mut g, YOU, nobody, 0).is_none());
    let w = watcher(&mut g, Some(YOU));
    assert!(offered(&mut g, YOU, w, 0).is_some());
    g.state.update_obj(w, |o| o.controller = THEM);
    assert!(offered(&mut g, THEM, w, 0).is_none());
}

/// No creature type is read as a revealed player, nor a player as a type.
#[test]
fn a_revealed_type_and_a_revealed_player_are_told_apart() {
    let mut g = game();
    let w = watcher(&mut g, Some(THEM));
    put_on_the_stack(&mut g, w, 0);
    let mut item = *g.state.stack.last().expect("the ability");
    item.choice = StackItem::reveal(cantrip_state::Revealed::Subtype(Subtype::Goblin));
    assert_eq!((item.announced_type(), item.revealed_player()), (Some(Subtype::Goblin), None));
    item.choice = StackItem::reveal(cantrip_state::Revealed::Player(YOU));
    assert_eq!((item.announced_type(), item.revealed_player()), (None, Some(YOU)));
    item.choice = 0;
    assert_eq!((item.announced_type(), item.revealed_player()), (None, None));
}
