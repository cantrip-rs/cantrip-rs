//! Restarting the game (CR 728): what is in the new game, what is not, how it begins, and that the game-log tree goes back and forth
//! across it. The cards are shaped as Karn Liberated is; Karn's own scenarios play the real one.

use crate::actions::stack_item;
use crate::{Cx, Game, SeatVariant, Setup, tree};
use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_state::{FixedShuffle, Frame, FrameKind, Merge, MergedPart};

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);
const THIRD: PlayerId = PlayerId(2);

/// "Restart the game, leaving in exile all non-Aura permanent cards exiled with this. Then put those cards onto the battlefield
/// under your control."
fn restart(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    let with = g.exiled_with(g.linked(item));
    if g.stage() == 0 {
        let left: Vec<ObjectId> = with.into_iter().filter(|&id| !g.chars(id).has_subtype(Subtype::Aura)).collect();
        return Err(g.restart_then(1, &left));
    }
    let all: Vec<_> = with.into_iter().map(|id| (id, item.controller, false, item.controller)).collect();
    g.put_all_onto_battlefield_by(&all, &[])?;
    Ok(())
}
fn gain_one(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    g.gain_life(item.controller, 1);
    Ok(())
}
fn always(_: &dyn Query, _: &Asker) -> bool {
    true
}
fn no_filler(q: &dyn Query, deck: &StartingDeck) -> bool {
    !deck.cards.iter().any(|&id| q.chars(id).name == LOUD.name)
}

const CREATURE: CardDef = CardDef { types: TypeSet::of(&[CardType::Creature]), power: Some(2), toughness: Some(2), ..CardDef::BLANK };
static KARN: CardDef = CardDef {
    name: "Restart Test Karn",
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[ability(cost("{0}"), restart, "{0}: Restart the game.")],
    ..CardDef::BLANK
};
static FILLER: CardDef = CardDef { name: "Restart Test Filler", types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };
static BEAR: CardDef = CardDef { name: "Restart Test Bear", ..CREATURE };
static LOUD: CardDef = CardDef { name: "Restart Test Loud Bear", abilities: &[triggered(triggers::THIS_ENTERS, gain_one, "When this enters, you gain 1 life.")], ..CREATURE };
static PART: CardDef = CardDef { name: "Restart Test Part", ..CREATURE };
static LEADER: CardDef = CardDef { name: "Restart Test Leader", ..CREATURE };
static FRIEND: CardDef = CardDef { name: "Restart Test Friend", companion: Some(no_filler), ..CREATURE };
static AURA: CardDef = CardDef {
    name: "Restart Test Aura",
    types: TypeSet::of(&[CardType::Enchantment]),
    subtypes: SubtypeSet::of(&[Subtype::Aura]),
    enchant: Some(targets::CREATURE),
    ..CardDef::BLANK
};
static LEYLINE: CardDef = CardDef {
    name: "Restart Test Leyline",
    types: TypeSet::of(&[CardType::Enchantment]),
    opening_hand: Some(OpeningHandAction { condition: always, counter: None, exile_from_hand: 0 }),
    ..CardDef::BLANK
};
static EMBLEM: CardDef = CardDef { name: "Restart Test Emblem", has_cost: false, ..CardDef::BLANK };

fn table() -> &'static CardTable {
    static TABLE: std::sync::OnceLock<&'static CardTable> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| Box::leak(Box::new(CardTable::new([&KARN, &FILLER, &BEAR, &LOUD, &PART, &LEADER, &FRIEND, &AURA, &LEYLINE, &EMBLEM]))))
}

/// A game under way: your precombat main phase of turn 6, each player with a library of ten fillers and an empty hand, and nothing on the
/// agenda but your priority. Every answer is checked by going up the game-log tree and back (`Game::verify`).
fn game(setup: Setup) -> Game {
    let mut g = Game::new(table(), &setup);
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    for p in g.state.seats() {
        for id in g.state.zone(Zone::hand(p)).to_vec() {
            g.state.zone_remove(Zone::hand(p), id);
            g.state.update_obj(id, |o| o.zone = Zone::library(p));
            g.state.zone_push(Zone::library(p), id);
        }
    }
    g.state.update_turn(|t| {
        (t.number, t.active, t.priority) = (6, THEM, YOU);
        t.set_step(Step::PrecombatMain);
    });
    g.state.frame_push(Frame::new(FrameKind::Priority));
    g.verify = true;
    g
}

fn decks(players: usize) -> Setup {
    Setup { decks: vec![vec![table().id_of(&FILLER); 10]; players], ..Default::default() }
}

fn put(g: &mut Game, def: &'static CardDef, owner: PlayerId, controller: PlayerId, zone: Zone) -> ObjectId {
    let mut obj = Obj::new(g.cards.id_of(def), owner, zone);
    obj.timestamp = g.state.timestamp();
    obj.controller = controller;
    obj.controlled_since = 1;
    let id = g.state.push_obj(obj);
    g.state.zone_push(zone, id);
    id
}

fn cx(g: &mut Game) -> Cx<'_> {
    Cx { g, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

fn own(g: &Game, karn: ObjectId) -> Linked {
    Linked { object: karn, text: g.cards.linked_card(g.cards.id_of(&KARN)), acquired: Acquired::OWN }
}

/// `card` exiled with `karn`.
fn exile(g: &mut Game, card: ObjectId, karn: ObjectId) {
    let by = own(g, karn);
    cantrip_api::Game::exile_with(&mut cx(g), &[card], by, false);
}

/// `karn`'s ability, which `player` controls, goes on the stack and resolves, up to the first question of the new game.
fn resolve(g: &mut Game, karn: ObjectId, player: PlayerId) {
    let ability = AbilityRef { card: g.cards.id_of(&KARN), index: 0 };
    g.state.stack_push(stack_item(StackKind::Activated, karn, ability, player, &[]));
    let serial = g.state.stack.last().expect("the ability").serial;
    g.state.frame_push(Frame::new(FrameKind::Resolve { serial }));
    g.run();
}

fn say(g: &mut Game, answer: Answer) {
    let (id, player) = { let r = g.pending().expect("a question"); (r.id, r.player) };
    g.answer(id, player, answer).expect("a legal answer");
}

/// `player`, who has priority, activates `karn`'s ability, and everyone passes until it resolves.
fn activate(g: &mut Game, karn: ObjectId, player: PlayerId) {
    let games = g.past.len();
    while g.past.len() == games {
        let Request { player: asked, kind, .. } = g.pending().cloned().expect("a question");
        let answer = match &kind {
            RequestKind::Priority { options } if asked == player && g.state.stack.is_empty() => {
                let option = options.iter().find(|o| o.kind == ActionKind::ActivateAbility && o.source == Some(karn)).expect("it may be activated");
                Answer::Act(Action::of(option))
            }
            RequestKind::PayCosts { options, .. } => Answer::Act(Action::of(options.iter().find(|o| o.kind == ActionKind::ConfirmCasting).expect("it costs nothing"))),
            RequestKind::Priority { .. } => Answer::Pass,
            other => panic!("{other:?}"),
        };
        say(g, answer);
    }
}

/// Every player keeps, in the order they are asked.
fn keep(g: &mut Game) -> Vec<PlayerId> {
    let mut asked = Vec::new();
    while let Some(Request { player, kind: RequestKind::Mulligan { .. }, .. }) = g.pending().cloned() {
        asked.push(player);
        say(g, Answer::No);
    }
    asked
}

/// The names of the cards in a zone, in no order.
fn names(g: &Game, zone: Zone) -> Vec<&'static str> {
    let mut names: Vec<_> = g.state.zone(zone).iter().map(|&id| g.cards.get(g.state.obj(id).card).name).collect();
    names.sort();
    names
}

/// The deck `player` begins the new game with but for the fillers: library and hand.
fn deck(g: &Game, player: PlayerId) -> Vec<&'static str> {
    let mut all = [names(g, Zone::library(player)), names(g, Zone::hand(player))].concat();
    all.retain(|&n| n != FILLER.name);
    all.sort();
    all
}

/// CR 728.1, 728.2, 728.5 and what "a new game" means: every card is in its owner's deck again wherever it was, no token, copy, emblem,
/// effect or waiting ability is anywhere, and the history begins with it.
#[test]
fn every_card_goes_back_to_its_owners_deck_and_nothing_else_is_in_the_new_game() {
    let mut g = game(Setup { sideboards: vec![vec![table().id_of(&AURA)], Vec::new()], ..decks(2) });
    let karn = put(&mut g, &KARN, YOU, YOU, Zone::BATTLEFIELD);
    // Yours: one in hand, one in the graveyard, one phased out, one exiled by something else; theirs: one you control, face down.
    put(&mut g, &BEAR, YOU, YOU, Zone::hand(YOU));
    put(&mut g, &BEAR, YOU, YOU, Zone::graveyard(YOU));
    put(&mut g, &BEAR, YOU, YOU, Zone::PHASED_OUT);
    put(&mut g, &BEAR, YOU, YOU, Zone::exile(YOU));
    let stolen = put(&mut g, &LOUD, THEM, YOU, Zone::BATTLEFIELD);
    g.state.update_obj(stolen, |o| o.face_down = true);
    // Two cards that are one permanent, one of them a token's.
    let merged = put(&mut g, &PART, YOU, YOU, Zone::BATTLEFIELD);
    let part = |card: &'static CardDef, token| MergedPart { card: table().id_of(card), face: table().id_of(card), token, commander_id: None, copy: None, on_top: false, timestamp: 1, prior: None, melded: false, face_down: false };
    g.state.set_merge(merged, Merge { own_face: table().id_of(&PART), own_token: false, own_commander_id: None, own_face_down: None, parts: vec![part(&PART, false), part(&LOUD, true)] });
    let token = put(&mut g, &LOUD, YOU, YOU, Zone::BATTLEFIELD);
    g.state.update_obj(token, |o| o.token = true);
    let copy = put(&mut g, &LOUD, YOU, YOU, Zone::exile(YOU));
    g.state.update_obj(copy, |o| o.card_copy = true);
    // A spell of theirs waits under the ability, and an emblem was made.
    let spell = put(&mut g, &BEAR, THEM, THEM, Zone::STACK);
    g.state.stack_push(stack_item(StackKind::Spell, spell, AbilityRef::spell(table().id_of(&BEAR)), THEM, &[]));
    cantrip_api::Game::create_emblem(&mut cx(&mut g), table().id_of(&EMBLEM), YOU);
    // Exiled with Karn: a card of theirs, and an Aura.
    let theirs = put(&mut g, &LOUD, THEM, THEM, Zone::BATTLEFIELD);
    let aura = put(&mut g, &AURA, YOU, YOU, Zone::graveyard(YOU));
    exile(&mut g, theirs, karn);
    exile(&mut g, aura, karn);
    g.state.update_player(YOU, |p| (p.life, p.citys_blessing, p.monarch) = (3, true, true));
    // Counters on a player, and an effect that lasts for the rest of the game (Stigma Lasher, in Karn's ruling).
    cantrip_api::Game::give_poison(&mut Cx { doer: Some(YOU), ..cx(&mut g) }, YOU, 3);
    cantrip_api::Game::change_energy(&mut Cx { doer: Some(YOU), ..cx(&mut g) }, YOU, 2);
    cantrip_api::Game::add_effect(&mut cx(&mut g), karn, karn, EffectKind::CantGainLife(YOU), Duration::Indefinite);
    assert!(g.state.player(YOU).poison() == 3 && !g.state.effects.is_empty());
    g.state.set_extra_turns(vec![cantrip_state::ExtraTurn { player: THEM, id: 1 }]);
    g.state.update_turn(|t| t.day_night = DayNight::Night);
    let before = g.state.objects.len();

    resolve(&mut g, karn, YOU);

    // The one who restarted it starts it, and is asked first whether to keep.
    assert!(matches!(g.pending(), Some(Request { player: YOU, kind: RequestKind::Mulligan { mulligans: 0 }, .. })));
    assert_eq!((g.state.turn.number, g.state.turn.starting, g.state.turn.active, g.state.turn.day_night), (0, YOU, YOU, DayNight::default()));
    assert_eq!(g.state.outcome, Outcome::InProgress, "nobody won, lost or drew the game that ended");
    assert_eq!(deck(&g, YOU), [AURA.name, BEAR.name, BEAR.name, BEAR.name, BEAR.name, KARN.name, PART.name, PART.name]);
    assert_eq!(deck(&g, THEM), [BEAR.name, LOUD.name]);
    for p in [YOU, THEM] {
        assert_eq!(g.state.zone(Zone::hand(p)).len(), 7);
        assert_eq!((g.state.player(p).life, g.state.player(p).citys_blessing, g.state.player(p).monarch), (20, false, false));
        assert_eq!((g.state.player(p).poison(), g.state.player(p).energy()), (0, 0));
    }
    assert_eq!(names(&g, Zone::sideboard(YOU)), [AURA.name], "no card moves between a deck and a sideboard");
    assert_eq!(names(&g, Zone::exile(THEM)), [LOUD.name], "the card exiled with Karn is left there");
    for zone in [Zone::BATTLEFIELD, Zone::PHASED_OUT, Zone::STACK, Zone::COMMAND, Zone::exile(YOU), Zone::graveyard(YOU), Zone::graveyard(THEM)] {
        assert!(g.state.zone(zone).is_empty(), "{zone:?}");
    }
    assert!(g.state.stack.is_empty() && g.state.effects.is_empty() && g.state.triggers.is_empty() && g.state.extra_turns.is_empty());

    // The old objects are gone, and none of the new game's is one of them.
    assert!((0..before).all(|i| !crate::live(&g.state, ObjectId(i as u32)) && g.state.objects[i].became.is_none_or(|b| b.index() < before)));
    assert!(g.state.zones.iter().flatten().all(|id| id.index() >= g.state.began.objects as usize));

    // The history: the ended game's last event says so, the face-down permanent having been revealed; the new one's begins anew.
    let ended: Vec<Event> = g.past.iter().map(|r| r.event).collect();
    assert_eq!(ended.last(), Some(&Event::GameRestarted { player: YOU }));
    assert!(ended.contains(&Event::Revealed { player: THEM, card: stolen }));
    assert_eq!(g.state.began.records as usize, g.past.len());
    assert_eq!(g.log.first().map(|r| r.serial), Some(0));
    assert!(g.history().all().iter().all(|r| r.turn == 0 && matches!(r.event, Event::ZoneChange { .. } | Event::Drew { .. })), "only the opening hands: {:?}", g.log);
}

/// CR 728.4: the effect goes on just before the first turn's untap step, once the hands are kept and the opening-hand actions
/// taken; what it triggers waits for the first upkeep. What it put there can attack on that turn (Karn's ruling), and the first turn of
/// a two-player game has no draw step (CR 103.8a).
#[test]
fn the_effect_finishes_before_the_first_untap_step_and_its_triggers_wait_for_the_first_upkeep() {
    let mut g = game(decks(2));
    let karn = put(&mut g, &KARN, YOU, YOU, Zone::BATTLEFIELD);
    let theirs = put(&mut g, &LOUD, THEM, THEM, Zone::BATTLEFIELD);
    exile(&mut g, theirs, karn);
    // The one card you draw first in the new game, under the shuffles a script fixes: the library as it lay, then the rest.
    let leyline = put(&mut g, &LEYLINE, YOU, YOU, Zone::library(YOU));
    g.state.zone_remove(Zone::library(YOU), leyline);
    g.state.zone_insert(Zone::library(YOU), 0, leyline);
    g.state.fix_shuffles(&[FixedShuffle::Keep, FixedShuffle::Keep]);
    resolve(&mut g, karn, YOU);

    assert_eq!(keep(&mut g), [YOU, THEM]);
    assert!(matches!(g.pending(), Some(Request { player: YOU, kind: RequestKind::May { .. }, .. })), "the opening-hand action: {:?}", g.pending());
    assert!(g.state.battlefield().is_empty(), "the effect waits for it");
    say(&mut g, Answer::Yes);
    assert_eq!(names(&g, Zone::BATTLEFIELD), [LEYLINE.name, LOUD.name]);
    let loud = *g.state.battlefield().iter().find(|&&id| g.state.obj(id).card == table().id_of(&LOUD)).expect("the card exiled with Karn");
    assert_eq!((g.state.obj(loud).owner, g.state.obj(loud).controller), (THEM, YOU));

    // Its enters ability is on the stack at the first priority there is: the first upkeep's.
    assert_eq!((g.state.turn.number, g.state.turn.active, g.state.turn.step()), (1, YOU, Step::Upkeep));
    assert_eq!((g.state.stack.len(), g.state.player(YOU).life), (1, 20));
    assert!(!crate::summoning_sick(g.cards, &g.state, &g.log, loud), "controlled continuously since the turn began");
    let hand = g.state.zone(Zone::hand(YOU)).len();
    while g.state.turn.step() != Step::PrecombatMain {
        say(&mut g, Answer::Pass);
    }
    assert_eq!((g.state.player(YOU).life, g.state.zone(Zone::hand(YOU)).len()), (21, hand), "no draw step");
}

/// The restart is a step of the game as any other: the game-log tree goes back before it and forward again, to the same game in every
/// field and event, and a search's fork made in the new game goes on from there. (`Game::verify` checks each answer the same way.)
#[test]
fn the_game_goes_back_before_a_restart_and_forward_again() {
    let mut g = game(decks(2));
    let karn = put(&mut g, &KARN, YOU, YOU, Zone::BATTLEFIELD);
    let theirs = put(&mut g, &LOUD, THEM, THEM, Zone::BATTLEFIELD);
    exile(&mut g, theirs, karn);
    g.run();
    let root = (g.checkpoint(), g.state.clone(), g.log.clone());
    assert!(!root.2.is_empty());
    activate(&mut g, karn, YOU);
    assert!(g.state.restarted());
    let mut nodes = vec![(g.checkpoint(), g.state.clone(), g.log.clone(), g.past.clone())];
    say(&mut g, Answer::Yes);
    nodes.push((g.checkpoint(), g.state.clone(), g.log.clone(), g.past.clone()));
    while g.state.turn.number == 0 {
        let answer = match g.pending().expect("a question").kind.clone() {
            RequestKind::Mulligan { .. } => Answer::No,
            RequestKind::ChooseCards { cards, .. } => Answer::Cards(vec![cards[0]]),
            other => panic!("{other:?}"),
        };
        say(&mut g, answer);
        nodes.push((g.checkpoint(), g.state.clone(), g.log.clone(), g.past.clone()));
    }
    let at = |g: &Game, (node, state, log, past): &(tree::NodeId, GameState, Vec<Record>, Vec<Record>)| {
        assert!(g.checkpoint() == *node && g.state == *state && g.log == *log && g.past == *past);
    };
    for _ in 0..2 {
        g.goto(root.0);
        assert!(g.state == root.1 && g.log == root.2 && g.past.is_empty() && !g.state.restarted());
        for node in &nodes {
            g.goto(node.0);
            at(&g, node);
        }
    }
    // Two answers further back at a time, and a copy of the game, which has its own tree of what is to come.
    for node in nodes.iter().rev().step_by(2) {
        g.goto(node.0);
        at(&g, node);
        let mut fork = g.fork_for_search();
        let here = fork.checkpoint();
        if matches!(g.pending(), Some(Request { kind: RequestKind::Mulligan { .. }, .. })) {
            say(&mut fork, Answer::No);
            fork.goto(here);
        }
        assert!(fork.state == node.1 && fork.log == node.2 && fork.past == node.3);
    }
}

/// CR 728.1: a player who has left is in no game after it. Two of three start the new one, so it is a two-player game: the first mulligan
/// puts a card on the bottom (CR 103.5c) and the first turn has no draw step (CR 103.8a). Three make it a multiplayer game again.
#[test]
fn a_player_who_had_left_is_not_in_the_new_game() {
    for left in [true, false] {
        let mut g = game(decks(3));
        let karn = put(&mut g, &KARN, THIRD, THIRD, Zone::BATTLEFIELD);
        if left {
            g.concede(THEM);
        }
        resolve(&mut g, karn, THIRD);
        assert_eq!(g.state.players_at_start(), if left { 2 } else { 3 });
        say(&mut g, Answer::Yes);
        let rest = if left { vec![YOU] } else { vec![YOU, THEM] };
        for &p in &rest {
            assert_eq!(g.pending().map(|r| r.player), Some(p), "in turn order from the one who restarted it");
            say(&mut g, Answer::No);
        }
        let bottom = matches!(g.pending(), Some(Request { player: THIRD, kind: RequestKind::ChooseCards { .. }, .. }));
        assert_eq!(bottom, left, "the first mulligan is free only in a multiplayer game");
        if bottom {
            let RequestKind::ChooseCards { cards, .. } = g.pending().expect("asked").kind.clone() else { unreachable!() };
            say(&mut g, Answer::Cards(vec![cards[0]]));
        }
        keep(&mut g);
        assert_eq!((g.state.turn.active, g.state.turn.number), (THIRD, 1));
        assert_eq!(g.state.zone(Zone::hand(THEM)).is_empty() && g.state.zone(Zone::library(THEM)).is_empty(), left);
        while g.state.turn.step() != Step::PrecombatMain {
            say(&mut g, Answer::Pass);
        }
        let drew = g.history().all().iter().any(|r| r.turn == 1 && matches!(r.event, Event::Drew { .. }));
        assert_eq!(drew, !left);
    }
}

/// CR 103.2c, 728.5a: a commander begins the new game in the command zone wherever it was, unless it was exempted; either way it is that
/// deck's commander still, with no cast and no damage of the game before counted (Karn's rulings). Life totals begin at 40 again.
#[test]
fn a_commander_starts_over_from_the_command_zone_unless_it_was_left_in_exile() {
    for exempt in [false, true] {
        let leader = table().id_of(&LEADER);
        let mut g = game(Setup { commander: true, commanders: vec![vec![leader], vec![leader]], ..decks(2) });
        let karn = put(&mut g, &KARN, YOU, YOU, Zone::BATTLEFIELD);
        let theirs = *g.state.zone(Zone::COMMAND).iter().find(|&&id| g.state.obj(id).owner == THEM).expect("their commander");
        g.state.zone_remove(Zone::COMMAND, theirs);
        g.state.update_obj(theirs, |o| o.zone = Zone::BATTLEFIELD);
        g.state.zone_push(Zone::BATTLEFIELD, theirs);
        let known = crate::ops::last_known_of(&mut cx(&mut g), theirs);
        let known = g.state.last_known_push(known);
        cx(&mut g).record(Event::Damage { source: theirs, target: Target::Player(YOU), amount: 20, kind: DamageKind::new(true, ColorSet::NONE), controller: THEM, recipient_excess: 0, known, together: false });
        assert_eq!(g.commander_damage(theirs, YOU), 20);
        if exempt {
            exile(&mut g, theirs, karn);
        }
        resolve(&mut g, karn, YOU);
        let command = |g: &Game, p| g.state.zone(Zone::COMMAND).iter().copied().find(|&id| g.state.obj(id).owner == p);
        let mine = command(&g, YOU).expect("yours is there");
        assert!(g.state.obj(mine).commander && g.state.obj(mine).commander_id.is_some());
        assert_eq!(command(&g, THEM).is_none(), exempt);
        for p in [YOU, THEM] {
            assert_eq!(cantrip_mechanics::commander::owned_by(&g.state, p).count(), 1, "the one it was in the game before is none of theirs now");
        }
        assert!(deck(&g, THEM).is_empty(), "in the command zone or in exile, not in the deck");
        assert_eq!((g.state.player(YOU).life, g.state.player(THEM).starting_life), (40, 40));
        keep(&mut g);
        let theirs = if exempt { g.state.battlefield()[0] } else { command(&g, THEM).expect("theirs too") };
        assert!(g.state.obj(theirs).commander, "it is that deck's commander all the same");
        assert_eq!((g.state.obj(theirs).owner, g.state.obj(theirs).controller), (THEM, if exempt { YOU } else { THEM }));
        assert_eq!((g.commander_damage(theirs, YOU), g.commander_cast_count(theirs)), (0, 0));
    }
}

/// CR 103.2b: who may reveal a companion is judged again of the deck as it is, and each is asked, before any card is drawn: one player's
/// deck has a card its condition does not allow, which was brought into the game.
#[test]
fn a_companion_is_chosen_anew() {
    let friend = table().id_of(&FRIEND);
    for (allowed, reveal) in [(true, true), (true, false), (false, false)] {
        let mut g = game(Setup { sideboards: vec![vec![friend], Vec::new()], ..decks(2) });
        let karn = put(&mut g, &KARN, YOU, YOU, Zone::BATTLEFIELD);
        if !allowed {
            put(&mut g, &LOUD, YOU, YOU, Zone::graveyard(YOU));
        }
        g.state.update_player(YOU, |p| p.companion = Some(ObjectId(0)));
        resolve(&mut g, karn, YOU);
        let asked = matches!(g.pending(), Some(Request { player: YOU, kind: RequestKind::May { purpose: Purpose::Ask(q), .. }, .. }) if q.verb == crate::REVEAL_COMPANION.verb);
        assert_eq!(asked, allowed);
        if asked {
            assert!(g.state.zone(Zone::hand(YOU)).is_empty());
            say(&mut g, if reveal { Answer::Yes } else { Answer::No });
        }
        let outside = g.state.zone(Zone::sideboard(YOU))[0];
        assert_eq!(g.state.player(YOU).companion, reveal.then_some(outside));
        assert_eq!(keep(&mut g), [YOU, THEM]);
    }
}

/// The emblem of a vanguard card is there from the start again (CR 902.3), and one a player got in the game before is not.
#[test]
fn a_variants_emblem_begins_the_new_game_and_no_other_does() {
    let emblem = table().id_of(&EMBLEM);
    let mut g = game(Setup { variant: vec![SeatVariant { starting_life: Some(17), starting_hand_size: Some(6), maximum_hand_size: Some(8), emblems: vec![emblem] }, SeatVariant::default()], ..decks(2) });
    let karn = put(&mut g, &KARN, YOU, YOU, Zone::BATTLEFIELD);
    cantrip_api::Game::create_emblem(&mut cx(&mut g), emblem, THEM);
    assert_eq!(g.state.zone(Zone::COMMAND).len(), 2);
    resolve(&mut g, karn, YOU);
    let emblems: Vec<_> = g.state.zone(Zone::COMMAND).iter().map(|&id| (g.state.obj(id).owner, g.state.obj(id).card)).collect();
    assert_eq!(emblems, [(YOU, emblem)]);
    let you = g.state.player(YOU);
    assert_eq!((you.life, you.maximum_hand_size, g.state.zone(Zone::hand(YOU)).len()), (17, 8, 6));
}

/// CR 800.4a: the player whose ability restarted the game leaves before it has finished resolving, taking it with them: the cards it
/// left in exile stay there, and the others play on.
#[test]
fn the_one_who_restarted_it_leaves_during_the_opening() {
    let mut g = game(decks(3));
    let karn = put(&mut g, &KARN, YOU, YOU, Zone::BATTLEFIELD);
    let theirs = put(&mut g, &LOUD, THEM, THEM, Zone::BATTLEFIELD);
    exile(&mut g, theirs, karn);
    resolve(&mut g, karn, YOU);
    say(&mut g, Answer::No);
    g.concede(YOU);
    assert_eq!(keep(&mut g), [THEM, THIRD]);
    assert!(g.state.battlefield().is_empty());
    assert_eq!(names(&g, Zone::exile(THEM)), [LOUD.name]);
    assert!(!g.is_over() && g.state.turn.number == 1 && g.pending().is_some_and(|r| r.player != YOU));
}

/// A restarted game can be restarted: the cards the first one put onto the battlefield are cards of the second as any other, and the
/// history of both lies behind it.
#[test]
fn a_restarted_game_is_restarted_again() {
    let mut g = game(decks(2));
    let karn = put(&mut g, &KARN, YOU, YOU, Zone::BATTLEFIELD);
    let theirs = put(&mut g, &LOUD, THEM, THEM, Zone::BATTLEFIELD);
    exile(&mut g, theirs, karn);
    resolve(&mut g, karn, YOU);
    keep(&mut g);
    let first = g.past.len();
    // The other player's this time, found and played in the new game, which has exiled nothing. (Dealt into it for the test, before it
    // is asked anything of the card.)
    let again = put(&mut g, &KARN, THEM, THEM, Zone::BATTLEFIELD);
    g.state.update_turn(|t| {
        (t.active, t.priority) = (THEM, THEM);
        t.set_step(Step::PrecombatMain);
    });
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    g.state.frame_push(Frame::new(FrameKind::Priority));
    g.run();
    let back = g.checkpoint();
    let (state, log) = (g.state.clone(), g.log.clone());
    activate(&mut g, again, THEM);
    assert!(matches!(g.pending(), Some(Request { player: THEM, kind: RequestKind::Mulligan { .. }, .. })));
    assert!(g.past.len() > first && g.state.began.records as usize == g.past.len());
    assert_eq!(g.past.iter().filter(|r| matches!(r.event, Event::GameRestarted { .. })).map(|r| r.event).collect::<Vec<_>>(), [Event::GameRestarted { player: YOU }, Event::GameRestarted { player: THEM }]);
    assert_eq!(deck(&g, THEM), [KARN.name, LOUD.name]);
    assert_eq!(deck(&g, YOU), [KARN.name]);
    assert!(g.state.zone(Zone::exile(THEM)).is_empty());
    // Back to the game between the two: its own history, and the first game's behind it.
    g.goto(back);
    assert_eq!(g.past.len(), first);
    assert!(g.state == state && g.log == log && g.state.began.records as usize == first);
}

/// CR 728.3, 704.5b: a player with fewer than seven cards loses as state-based actions are checked during the first upkeep, not before,
/// whatever mulligans they take.
#[test]
fn a_player_with_too_few_cards_loses_in_the_first_upkeep() {
    let few = |n: usize| Setup { decks: vec![vec![table().id_of(&FILLER); 10], vec![table().id_of(&FILLER); n]], ..Default::default() };
    for (cards, mulligan) in [(7, false), (6, false), (6, true)] {
        let mut g = game(few(cards));
        let karn = put(&mut g, &KARN, YOU, YOU, Zone::BATTLEFIELD);
        resolve(&mut g, karn, YOU);
        say(&mut g, Answer::No);
        assert!(matches!(g.pending(), Some(Request { player: THEM, .. })), "still in the game as they declare");
        if mulligan {
            say(&mut g, Answer::Yes);
            let RequestKind::ChooseCards { cards, .. } = g.pending().expect("asked").kind.clone() else { panic!("a card for the bottom") };
            say(&mut g, Answer::Cards(vec![cards[0]]));
        }
        say(&mut g, Answer::No);
        assert_eq!(g.state.outcome, if cards < 7 { Outcome::Won(YOU) } else { Outcome::InProgress }, "{cards} {mulligan}");
        assert_eq!((g.state.turn.number, g.state.turn.step()), (1, Step::Upkeep));
    }
}
