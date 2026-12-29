//! "Their last turn" is the last turn the player took (`history::last_turn_of`): the most recent before this one that began
//! for them (`Event::TurnBegan`), extra turns included (CR 500.7). A skipped turn was never taken (CR 614.10): what its skip
//! did (Time Vault's untap) is recorded under the number of the turn taken next, which reuses it, before that turn begins, so
//! neither the number nor the active player of a record says whose turn it was. The histories are built here, turn by turn,
//! as the rules record them (`cantrip_rules::turn::begin_step`); the scenarios play them (Giant Turtle, Weathered Sentinels,
//! Arboria with Time Vault).

use cantrip_api::*;
use cantrip_mechanics::history;
use cantrip_rules::{Game as RulesGame, Setup};

const A: PlayerId = PlayerId(0);
const B: PlayerId = PlayerId(1);
const C: PlayerId = PlayerId(2);
/// A's creature, B's creature, and A's Time Vault.
const A_CREATURE: ObjectId = ObjectId(1);
const B_CREATURE: ObjectId = ObjectId(2);
const VAULT: ObjectId = ObjectId(3);

static FILLER: CardDef = CardDef { name: "Last turn filler", types: TypeSet::of(&[CardType::Artifact]), ..CardDef::BLANK };

struct Log {
    game: RulesGame,
}

impl Log {
    fn new() -> Log {
        let cards = Box::leak(Box::new(CardTable::new([&FILLER])));
        Log { game: RulesGame::new(cards, &Setup { decks: vec![vec![], vec![], vec![]], ..Default::default() }) }
    }

    fn record(&mut self, turn: u32, step: Step, active: PlayerId, event: Event) {
        let serial = self.game.log.len() as u32;
        self.game.log.push(Record { serial, turn, step, active, cause: Cause::Turn, event });
    }

    /// `player` takes turn `turn`, an extra turn or not.
    fn turn(&mut self, turn: u32, player: PlayerId, extra: bool) -> &mut Log {
        self.record(turn, Step::Untap, player, Event::TurnBegan { player, extra, untapped_lands: 0 });
        self
    }

    /// In the turn being taken, `attacker` is declared attacking `defender`.
    fn attack(&mut self, attacker: ObjectId, defender: PlayerId) -> &mut Log {
        let last = *self.game.log.last().expect("a turn began");
        let event = Event::Attacks { attacker, defender: Target::Player(defender), known: 0, defending: defender, required: false };
        self.record(last.turn, Step::DeclareAttackers, last.active, event);
        self
    }

    /// `player` skips the turn that would have been `turn`, untapping their Time Vault instead: recorded under that number,
    /// with them as the active player, outside any step of it.
    fn skip(&mut self, turn: u32, player: PlayerId) -> &mut Log {
        self.record(turn, Step::Cleanup, player, Event::Untapped { permanent: VAULT });
        self
    }

    /// The game is now in turn `turn`.
    fn now(&mut self, turn: u32, active: PlayerId) -> &RulesGame {
        self.game.state.update_turn(|t| {
            t.number = turn;
            t.active = active;
        });
        &self.game
    }
}

fn began(g: &RulesGame, player: PlayerId) -> Option<u32> {
    let records = history::last_turn_of(g, player);
    let first = records.first()?;
    assert!(matches!(first.event, Event::TurnBegan { player: p, .. } if p == player), "it starts at the turn's beginning");
    assert!(records.iter().all(|r| r.turn == first.turn && r.active == player), "and holds that turn alone");
    Some(first.turn)
}

/// Three players. A attacks C on turn 1; B and C take turns 2 and 3; A skips the turn that would have been 4, and B's turn
/// takes the number, in which B attacks C. On C's turn 5, A's last turn is turn 1, not the skipped one: B's attack is not A's,
/// and A's creature attacked during A's last turn.
#[test]
fn a_skipped_turn_is_not_the_last_turn_of_the_player_who_skipped_it() {
    let mut log = Log::new();
    log.turn(1, A, false).attack(A_CREATURE, C);
    log.turn(2, B, false);
    log.turn(3, C, false);
    log.skip(4, A);
    log.turn(4, B, false).attack(B_CREATURE, C);
    let g = log.now(5, C);

    assert_eq!(began(g, A), Some(1));
    assert_eq!(began(g, B), Some(4));
    assert_eq!(began(g, C), Some(3));
    assert!(history::attacked_during_last_turn_of(g, A, A_CREATURE));
    assert!(!history::attacked_during_last_turn_of(g, A, B_CREATURE), "B's attack in the turn that reused the number");
    assert!(history::attacked_during_last_turn_of(g, B, B_CREATURE));
}

/// Two turns skipped in a row, A's and then B's, both under the number C's turn then takes: each player's last turn is the
/// one they took before.
#[test]
fn two_skipped_turns_in_a_row_leave_each_players_last_turn_where_it_was() {
    let mut log = Log::new();
    log.turn(1, A, false).attack(A_CREATURE, B);
    log.turn(2, B, false).attack(B_CREATURE, A);
    log.turn(3, C, false);
    log.skip(4, A);
    log.skip(4, B);
    log.turn(4, C, false);
    let g = log.now(5, A);

    assert_eq!(began(g, A), Some(1));
    assert_eq!(began(g, B), Some(2));
    assert_eq!(began(g, C), Some(4));
    assert!(history::attacked_during_last_turn_of(g, A, A_CREATURE));
    assert!(history::attacked_during_last_turn_of(g, B, B_CREATURE));
}

/// An extra turn is a turn taken (CR 500.7): A's extra turn 2, in which A attacks nobody, is A's last turn on turn 3, though
/// A attacked in turn 1. A player who has taken no turn has no last turn.
#[test]
fn an_extra_turn_is_the_last_turn_taken() {
    let mut log = Log::new();
    log.turn(1, A, false).attack(A_CREATURE, B);
    log.turn(2, A, true);
    let g = log.now(3, B);

    assert_eq!(began(g, A), Some(2));
    assert!(!history::attacked_during_last_turn_of(g, A, A_CREATURE));
    assert_eq!(began(g, B), None);
    assert_eq!(began(g, C), None);
    assert!(!history::attacked_during_last_turn_of(g, C, A_CREATURE));
}

/// Asked during a player's own turn, their last turn is the one before it; a turn that began and ended at once (its records
/// the beginning alone) is a turn taken, in which nothing attacked.
#[test]
fn during_their_own_turn_their_last_turn_is_the_one_before_and_an_empty_turn_counts() {
    let mut log = Log::new();
    log.turn(1, A, false).attack(A_CREATURE, B);
    log.turn(2, B, false);
    log.turn(3, A, false);
    log.turn(4, B, false);
    log.turn(5, A, false).attack(A_CREATURE, B);
    let g = log.now(5, A);

    assert_eq!(began(g, A), Some(3));
    assert!(!history::attacked_during_last_turn_of(g, A, A_CREATURE), "turn 3 began and ended with nothing in it");
}

/// "Attacked you during their last turn" (Weathered Sentinels) asks the same last turn: on C's turn 5, A, whose turn 4 was
/// skipped and taken by B, attacked C during A's last turn (turn 1) only if A attacked C then; B's attack on C in turn 4 is
/// B's.
#[test]
fn attacked_you_during_their_last_turn_skips_a_skipped_turn() {
    let mut log = Log::new();
    log.turn(1, A, false).attack(A_CREATURE, B);
    log.turn(2, B, false);
    log.turn(3, C, false);
    log.skip(4, A);
    log.turn(4, B, false).attack(B_CREATURE, C);
    let g = log.now(5, C);

    assert!(!history::attacked_you_during_their_last_turn(g, A, C), "B attacked C in the turn after A's skip");
    assert!(history::attacked_you_during_their_last_turn(g, A, B));
    assert!(history::attacked_you_during_their_last_turn(g, B, C));
    assert!(!history::attacked_you_during_their_last_turn(g, C, A));
}
