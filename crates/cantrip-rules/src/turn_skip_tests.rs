//! A permanent's standing replacement of a turn beginning that must be applied (CR 614.10, 500.11): "If an opponent would
//! begin an extra turn, that player skips that turn instead" (Trouble in Pairs, Stranglehold). It skips another player's
//! turn, is told whether the turn is an extra turn (CR 500.7), is never used up, and is chosen among with an effect that
//! makes the player skip their next turn (CR 616.1), which it leaves waiting when chosen (CR 614.10a).

use crate::{Cx, Flow, Game, Setup};
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

const ME: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

fn an_opponents_extra_turn(q: &dyn Query, asker: &Asker, turn: TurnBeginning) -> bool {
    turn.extra && q.state().opponents(asker.controller).any(|o| o == turn.player)
}

static FILLER: CardDef = CardDef { name: "Turn Skip Filler", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };
/// "If an opponent would begin an extra turn, that player skips that turn instead."
static SKIPPER: CardDef = CardDef {
    name: "Extra Turn Skipper",
    types: TypeSet::of(&[CardType::Enchantment]),
    turn_begin: &[TurnBeginRule { applies: an_opponents_extra_turn, on_skip: None, question: None, hint: "you skip this extra turn" }],
    ..CardDef::BLANK
};

/// A game whose turn 2 is `THEM`'s, about to begin (an extra turn if `extra` is not 0), with one Skipper on the battlefield
/// for each controller in `skippers`.
fn game(extra: u32, skippers: &[PlayerId]) -> Game {
    let cards: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, &SKIPPER])));
    let filler = cards.id_of(&FILLER);
    let mut game = Game::new(cards, &Setup { decks: vec![vec![filler; 20], vec![filler; 20]], ..Setup::default() });
    for &controller in skippers {
        let id = game.state.push_obj(Obj::new(cards.id_of(&SKIPPER), controller, Zone::BATTLEFIELD));
        game.state.zone_push(Zone::BATTLEFIELD, id);
    }
    game.state.see_statics();
    game.state.update_turn(|turn| {
        turn.number = 2;
        turn.active = THEM;
        turn.extra = extra;
        turn.set_step(Step::Untap);
    });
    game
}

/// `THEM` is made to skip their next turn by an effect of `ME`'s, as Ral Zarek's would.
fn skip_next_turn(game: &mut Game) {
    let source = game.state.zone(Zone::BATTLEFIELD).first().copied().expect("a Skipper");
    let timestamp = game.state.timestamp();
    game.state.effect_push(ContinuousEffect {
        source,
        controller: ME,
        timestamp,
        affected: source,
        kind: EffectKind::SkipNextTurn(THEM),
        duration: Duration::Indefinite,
        words: Words::NONE,
    });
}

fn skips_waiting(game: &Game) -> usize {
    game.state.effects.iter().filter(|e| e.kind == EffectKind::SkipNextTurn(THEM)).count()
}

/// The untap step of the turn about to begin, each question answered in turn from `answers`: whether the turn began (its
/// record in the history), and how many questions were asked.
fn begin(game: &mut Game, answers: &[Answer]) -> (bool, usize) {
    game.state.frame_push(Frame::new(FrameKind::Settle));
    let frame = game.state.agenda.len() - 1;
    game.state.update_frame(frame, |f| f.answers = answers.iter().map(|a| (None, a.clone())).collect());
    let mut cx = Cx { g: game, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
    assert!(matches!(crate::turn::begin_step(&mut cx), Ok(Flow::Done)));
    assert!(cx.s().agenda[frame].pending.is_none(), "every question was answered");
    let asked = cx.cursor;
    let began = game.history().count(EventQuery::kind(EventMask::TURN_BEGAN).player(THEM)) > 0;
    if !began {
        assert_eq!(game.state.turn.step(), Step::Cleanup, "a skipped turn hands over to the next as cleanup would");
        assert_eq!(game.state.turn.number, 1, "a skipped turn is not counted");
    }
    (began, asked)
}

/// CR 614.10, 500.7: an opponent's extra turn is skipped, with nothing asked - the effect must be applied, and it is
/// another player's permanent's.
#[test]
fn an_opponents_extra_turn_is_skipped_unasked() {
    let mut g = game(7, &[ME]);
    assert_eq!(begin(&mut g, &[]), (false, 0));
}

/// The same opponent's turn of the ordinary rotation is not an extra turn, and begins.
#[test]
fn an_opponents_ordinary_turn_begins() {
    let mut g = game(0, &[ME]);
    assert_eq!(begin(&mut g, &[]), (true, 0));
}

/// An extra turn of the permanent's controller is not an opponent's, and begins.
#[test]
fn its_controllers_own_extra_turn_begins() {
    let mut g = game(7, &[THEM]);
    assert_eq!(begin(&mut g, &[]), (true, 0));
}

/// A permanent that has lost all its abilities skips nothing (CR 613.1f).
#[test]
fn a_skipper_that_lost_its_abilities_skips_nothing() {
    let mut g = game(7, &[ME]);
    let id = g.state.zone(Zone::BATTLEFIELD)[0];
    let timestamp = g.state.timestamp();
    g.state.effect_push(ContinuousEffect {
        source: id,
        controller: ME,
        timestamp,
        affected: id,
        kind: EffectKind::LoseAllAbilities,
        duration: Duration::Indefinite,
        words: Words::NONE,
    });
    g.state.see_statics();
    assert_eq!(begin(&mut g, &[]), (true, 0));
}

/// CR 616.1, 614.10a: with "skip your next turn" waiting, the player whose extra turn it is chooses which applies. The
/// standing skip chosen (the second option), the turn is skipped and the other waits on for the next turn; the one that waits
/// chosen (the first), it is used up. Either way one question.
#[test]
fn a_waiting_skip_is_used_up_only_when_chosen() {
    let mut standing = game(7, &[ME]);
    skip_next_turn(&mut standing);
    assert_eq!(begin(&mut standing, &[Answer::Index(1)]), (false, 1));
    assert_eq!(skips_waiting(&standing), 1);

    let mut waiting = game(7, &[ME]);
    skip_next_turn(&mut waiting);
    assert_eq!(begin(&mut waiting, &[Answer::Index(0)]), (false, 1));
    assert_eq!(skips_waiting(&waiting), 0);
}

/// On a turn that is not extra the standing skip does not apply: the waiting skip alone skips it, unasked, and is used up.
#[test]
fn a_waiting_skip_alone_skips_an_ordinary_turn() {
    let mut g = game(0, &[ME]);
    skip_next_turn(&mut g);
    assert_eq!(begin(&mut g, &[]), (false, 0));
    assert_eq!(skips_waiting(&g), 0);
}

/// Two standing skips are two effects, of which the player chooses one (CR 616.1): one question, and the turn is skipped.
#[test]
fn two_standing_skips_ask_which_applies() {
    let mut g = game(7, &[ME, ME]);
    assert_eq!(begin(&mut g, &[Answer::Index(1)]), (false, 1));
}

fn tapped_as_its_controllers_turn_would_begin(q: &dyn Query, asker: &Asker, turn: TurnBeginning) -> bool {
    turn.player == asker.controller && q.obj(asker.source).tapped
}

fn untap_it(g: &mut dyn cantrip_api::Game, asker: &Asker) -> Result<(), Suspend> {
    g.untap(asker.source);
    Ok(())
}

const SKIP_TURN: Question = Question::new("SkipTurn", "skip this turn?", "If you do, untap it", "Skip the turn", "Take the turn");

/// "If you would begin your turn while this artifact is tapped, you may skip that turn instead. If you do, untap this
/// artifact." (Time Vault.)
static VAULT: CardDef = CardDef {
    name: "Turn Skip Vault",
    types: TypeSet::of(&[CardType::Artifact]),
    turn_begin: &[TurnBeginRule { applies: tapped_as_its_controllers_turn_would_begin, on_skip: Some(untap_it), question: Some(&SKIP_TURN), hint: "you skip this turn and untap it" }],
    ..CardDef::BLANK
};

/// CR 614.10, 500.11: the skipped turn never began, so what the skip does instead happens in no step of it - Time Vault's
/// untap is not an untap during its controller's untap step - and is recorded under the number of the turn taken next,
/// which reuses it (Time Vault's ruling: it untaps "before anything else happens in the next turn"), with no beginning of a
/// turn: the turn a player last took is the last they began.
#[test]
fn what_a_skip_does_happens_in_no_untap_step_of_the_skipped_turn() {
    let cards: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, &VAULT])));
    let filler = cards.id_of(&FILLER);
    let mut g = Game::new(cards, &Setup { decks: vec![vec![filler; 20], vec![filler; 20]], ..Setup::default() });
    let vault = g.state.push_obj(Obj::new(cards.id_of(&VAULT), THEM, Zone::BATTLEFIELD));
    g.state.zone_push(Zone::BATTLEFIELD, vault);
    g.state.update_obj(vault, |o| o.tapped = true);
    g.state.see_statics();
    g.state.update_turn(|turn| {
        turn.number = 2;
        turn.active = THEM;
        turn.set_step(Step::Untap);
    });

    assert_eq!(begin(&mut g, &[Answer::Yes]), (false, 1));
    assert!(!g.state.obj(vault).tapped);
    let untap = g.history().select(EventQuery::kind(EventMask::UNTAPPED).object(vault)).next().copied().expect("the Vault untapped");
    assert_ne!(untap.step, Step::Untap, "no untap step of the skipped turn");
    assert_eq!(untap.turn, 2, "under the number of the turn taken next");
    assert_eq!(g.history().count(EventQuery::kind(EventMask::TURN_BEGAN)), 0);
}
