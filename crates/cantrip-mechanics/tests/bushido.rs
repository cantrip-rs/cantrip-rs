//! Bushido (CR 702.45): what triggers it, what each instance gives as it resolves, and the points a creature has.

use cantrip_api::*;
use cantrip_mechanics::bushido;
use cantrip_rules::{Game as RulesGame, Setup};
use cantrip_state::{Attacker, Frame, FrameKind, INLINE_TARGETS, Span};

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

static SAMURAI: CardDef = CardDef {
    name: "Bushido Test Samurai",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    abilities: &[
        bushido::trigger::<2>("Bushido 2"),
        bushido::counted(bushido::attacking_creatures, "Bushido X, where X is the number of attacking creatures"),
    ],
    delayed: &[bushido::trigger::<5>("Bushido 5")],
    ..CardDef::BLANK
};
static BEAR: CardDef = CardDef { name: "Bushido Test Bear", abilities: &[], delayed: &[], ..SAMURAI };

struct Board {
    game: RulesGame,
    samurai: ObjectId,
    bears: [ObjectId; 3],
    card: CardId,
}

fn board() -> Board {
    let cards: &'static CardTable = Box::leak(Box::new(CardTable::new([&SAMURAI, &BEAR])));
    let mut game = RulesGame::new(cards, &Setup { decks: vec![vec![], vec![]], ..Default::default() });
    let mut put = |def, owner| {
        let id = game.state.push_obj(Obj::new(cards.id_of(def), owner, Zone::BATTLEFIELD));
        game.state.zone_push(Zone::BATTLEFIELD, id);
        id
    };
    let samurai = put(&SAMURAI, YOU);
    let bears = [put(&BEAR, THEM), put(&BEAR, THEM), put(&BEAR, THEM)];
    Board { samurai, bears, card: cards.id_of(&SAMURAI), game }
}

fn attack_with(game: &mut RulesGame, creatures: &[ObjectId]) {
    let attackers = creatures.iter().map(|&id| Attacker::new(id, Target::Player(YOU), YOU, TypeSet::NONE)).collect();
    game.state.set_attackers(attackers);
}

/// How many of the Samurai's own abilities trigger on `event`.
fn triggered_by(b: &Board, event: &Event) -> usize {
    let asker = Asker::spell(b.samurai, YOU);
    SAMURAI.abilities.iter().filter(|a| matches!(a, AbilityDef::Triggered(t) if t.asked.expect("asked of its controller")(&b.game, &asker, event).is_some())).count()
}

/// Resolves one instance of the Samurai's bushido, and gives its power and toughness then.
fn resolve(b: &mut Board, ability: AbilityRef) -> (Option<i32>, Option<i32>) {
    b.game.state.stack_push(StackItem {
        chosen: None,
        event_amount: None,
        kind: StackKind::Triggered,
        object: b.samurai,
        ability,
        controller: YOU,
        inline_targets: [Target::None; INLINE_TARGETS],
        target_count: 0,
        inline_spec_of: [0; INLINE_TARGETS],
        x: 0,
        kicked: 0,
        counted: 0,
        paid: 0,
        modes: 0,
        way: 0,
        choice: 0,
        subject: Target::None,
        data: [0, 0],
        members: Span::default(),
        serial: 0,
        gift: None,
        shares: StackItem::NO_SHARES, slot_players: StackItem::NO_SHARES,
        opponent_choosing: None, target_check: Default::default(),
        spill: 0,
        exile_instead: ExileInsteads::NONE,
        flashback: false,
        attacking: false,
        since: 0,
        tapped_since: 0,
        copied: false,
        cast_known: u32::MAX,
        acquired: Acquired::OWN,
        instance: AbilityAcquisition::OWN,
        words: Words::NONE,
    });
    let serial = b.game.state.stack.last().unwrap().serial;
    b.game.state.frame_push(Frame::new(FrameKind::Resolve { serial }));
    b.game.run();
    let chars = b.game.chars(b.samurai);
    (chars.power, chars.toughness)
}

/// CR 702.45a-b, 509.3a, 509.3c: each instance triggers once as the creature blocks, for the declared attacker alone, and once
/// as it becomes blocked, never for each blocker, nor for another creature's block.
#[test]
fn each_bushido_instance_triggers_once_for_a_block_and_once_for_becoming_blocked() {
    let b = board();
    let [bear, other, _] = b.bears;
    let blocks = |blocker, attacker, declared| Event::Blocks { blocker, attacker, declared, blocker_was: InBlock::new(ColorSet::NONE, false), attacker_was: InBlock::new(ColorSet::NONE, false) };
    assert_eq!(triggered_by(&b, &blocks(b.samurai, bear, true)), 2);
    assert_eq!(triggered_by(&b, &blocks(b.samurai, other, false)), 0);
    assert_eq!(triggered_by(&b, &Event::BecameBlocked { attacker: b.samurai }), 2);
    assert_eq!(triggered_by(&b, &blocks(bear, b.samurai, true)), 0);
    assert_eq!(triggered_by(&b, &Event::BecameBlocked { attacker: bear }), 0);
}

/// CR 702.45b: each instance gives its own number, a counted one what it counts as it resolves (CR 608.2h).
#[test]
fn each_bushido_instance_gives_its_own_number() {
    let grown = |ability: fn(CardId) -> AbilityRef, attacking: usize| {
        let mut b = board();
        b.game.state.update_turn(|t| t.number = 1);
        let bears = b.bears;
        attack_with(&mut b.game, &bears[..attacking]);
        let ability = ability(b.card);
        resolve(&mut b, ability)
    };
    assert_eq!(grown(|card| AbilityRef { card, index: 0 }, 3), (Some(4), Some(4)));
    assert_eq!(grown(|card| AbilityRef { card, index: 1 }, 3), (Some(5), Some(5)));
    assert_eq!(grown(|card| AbilityRef { card, index: 1 }, 1), (Some(3), Some(3)));
    assert_eq!(grown(|card| AbilityRef { card, index: 1 }, 0), (Some(2), Some(2)));
    assert_eq!(grown(|card| AbilityRef::delayed(card, 0), 0), (Some(7), Some(7)));
}

/// The points of a creature are those of every bushido ability it has, a counted one's as the game is.
#[test]
fn bushido_points_add_up_every_instance() {
    let mut b = board();
    let points = |b: &Board, id| bushido::points(b.game.cards, &b.game.state, id, &b.game.chars(id));
    assert_eq!(points(&b, b.samurai), 2);
    let bears = b.bears;
    attack_with(&mut b.game, &bears[..2]);
    assert_eq!(points(&b, b.samurai), 4);
    assert_eq!(points(&b, bears[0]), 0);
}
