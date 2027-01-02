//! A game that is restarted (CR 728, Karn Liberated) under the AI: what a seat knew of the hidden zones is void once every card has been
//! shuffled into its deck, what it saw the opponent's deck hold is not, every world dealt shows the seat the game it is in, and a
//! search goes from one game into the next.

use std::path::{Path, PathBuf};

use cantrip_ai::cancel::CancelGuard;
use cantrip_ai::eval::{Evaluator, FeatureBatch, Outputs};
use cantrip_ai::record::table;
use cantrip_ai::search::{self, Config, WallClock};
use cantrip_ai::{EvalError, Knowledge, Prior, determinize, observe_indexed};
use cantrip_engine::*;
use cantrip_obs::InfoMode;
use cantrip_script::GameScript;

const BOT1: PlayerId = PlayerId(0);
const BOT2: PlayerId = PlayerId(1);

/// Bot1's Karn exiles Bot2's Memnite and an Island of Bot1's; Bot1 knows the top of its library, a Lightning Bolt Brainstorm put there.
/// Up to Bot1's third turn, with Karn at 14 loyalty.
const BEFORE: &str = "\
[Shuffles]
Keep
Keep
[Bot1 Deck]
Karn Liberated
Black Lotus
Gleemox x4
Brainstorm
Lightning Bolt
Island x32
[Bot2 Deck]
Memnite
Swamp x39
[Actions]
Bot1.Hand.Black Lotus.Cast
Bot1.Pass
Bot1.Hand.Gleemox.Cast
Bot1.Pass
Bot1.Hand.Gleemox.Cast
Bot1.Pass
Bot1.Hand.Gleemox.Cast
Bot1.Pass
Bot1.Hand.Gleemox.Cast
Bot1.Pass
Bot1.Battlefield.Black Lotus.Activate(Color: W)
Bot1.Battlefield.Gleemox.Activate(Color: W)
Bot1.Battlefield.Gleemox.Activate(Color: W)
Bot1.Battlefield.Gleemox.Activate(Color: W)
Bot1.Battlefield.Gleemox.Activate(Color: W)
Bot1.Hand.Karn Liberated.Cast
Bot1.Pass
Bot1.Battlefield.Karn Liberated.Activate(Bot2; Ability: +4)
Bot1.Pass
Bot2.Pass
Bot2.Choose(Memnite)
[T2 Bot2.Main1]
Bot2.Hand.Swamp.Play
[T3 Bot1.Main1]
Bot1.Battlefield.Gleemox.Activate(Color: U)
Bot1.Hand.Brainstorm.Cast
Bot1.Pass
Bot2.Pass
Bot1.Choose(Lightning Bolt; Island)
Bot1.Battlefield.Karn Liberated.Activate(Bot1; Ability: +4)
Bot1.Pass
Bot2.Pass
Bot1.Choose(Island)
[T5 Bot1.Main1]
";

const RESTART: &str = "\
Bot1.Battlefield.Karn Liberated.Activate(Ability: Restart)
";

fn handed(actions: &str) -> (Game, Request) {
    let script = GameScript::parse(&format!("{BEFORE}{actions}[Handover Bot1.Pass]\n"), "restart").expect("the script parses");
    let result = cantrip_script::run(&script).unwrap_or_else(|f| panic!("{}\n{}", f.message, f.report));
    assert!(result.handed_over);
    let game = result.game;
    let request = game.pending().cloned().expect("a request is outstanding");
    (game, request)
}

fn give(game: &mut Game, answer: Answer) {
    let r = game.pending().cloned().expect("a question");
    game.answer(r.id, r.player, answer).expect("a legal answer");
}

fn prior() -> Prior {
    let decks: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../decks");
    Prior::from_decks(&decks).expect("the decklists")
}

/// Every option alike, and the same value for whoever is asked.
struct Uniform;

impl Evaluator for Uniform {
    fn evaluate(&self, b: &FeatureBatch) -> Result<Outputs, EvalError> {
        Ok(Outputs { value: vec![0.0; b.rows], policy: b.options.iter().map(|&(_, n)| vec![0.0; n]).collect(), aux: vec![[0.0; 2]; b.rows] })
    }
}

fn hidden(game: &Game) -> Vec<ObjectId> {
    [BOT1, BOT2].into_iter().flat_map(|p| [Zone::library(p), Zone::hand(p)]).flat_map(|z| game.state.zone(z).to_vec()).collect()
}

fn seen(game: &Game, k: &Knowledge) -> Vec<(&'static str, u16)> {
    let mut all: Vec<_> = k.seen(BOT2).map(|(card, n)| (game.cards.get(card).name, n)).collect();
    all.sort();
    all
}

/// Whatever world is dealt, the seat sees the game it is in.
fn worlds_look_alike(game: &Game, prior: &Prior) {
    for seat in [BOT1, BOT2] {
        for mode in [InfoMode::Decklist, InfoMode::Hidden] {
            let knowledge = Knowledge::of(game, seat);
            let look = |g: &Game| observe_indexed(g, &knowledge, seat, mode).map(|(o, _)| cantrip_obs::to_bytes(&o));
            let before = look(game);
            // A seat that is not asked sees nothing new of a run in progress, as the opening is until its last hand is kept.
            assert!(before.is_some() || game.pending().is_some_and(|r| r.player != seat));
            for seed in 0..4 {
                let mut world = game.fork_for_search();
                world.reseed(seed);
                determinize(&mut world, &knowledge, seat, mode, prior, &mut Rng::new(seed));
                assert!(before == look(&world), "seat {} {mode:?} sees a different game", seat.0);
            }
        }
    }
}

#[test]
fn what_a_seat_knew_of_the_hidden_cards_is_void_after_a_restart() {
    let prior = prior();
    let (mut game, _) = handed(RESTART);
    let mut k = Knowledge::of(&game, BOT1);
    let top = game.state.zone(Zone::library(BOT1))[0];
    assert_eq!((game.name(top), k.knows(top)), ("Lightning Bolt", Some(true)));
    let of_the_deck = vec![("Memnite", 1), ("Swamp", 1)];
    assert_eq!(seen(&game, &k), of_the_deck);
    worlds_look_alike(&game, &prior);

    give(&mut game, Answer::Pass);
    give(&mut game, Answer::Pass);
    assert!(game.state.restarted() && matches!(game.pending(), Some(Request { player: BOT1, kind: RequestKind::Mulligan { .. }, .. })));
    k.update(&game);
    assert!(k == Knowledge::of(&game, BOT1), "what is learnt as the game goes is what the whole of it says");
    assert!(hidden(&game).into_iter().all(|id| k.knows(id).is_none()), "every card has been shuffled");
    assert_eq!(seen(&game, &k), of_the_deck, "what the opponent's deck holds is known all the same");
    worlds_look_alike(&game, &prior);

    // Into the new game's first turn, with the Memnite seen before on the battlefield: it is the one seen.
    while game.state.turn.number == 0 {
        give(&mut game, Answer::No);
        k.update(&game);
        worlds_look_alike(&game, &prior);
    }
    assert!(game.state.battlefield().iter().any(|&id| game.name(id) == "Memnite"));
    assert_eq!(seen(&game, &k), of_the_deck);
    assert!(k == Knowledge::of(&game, BOT1));
}

/// Bot1 searches with the ability on the stack, so that its lines go through the restart and into the new game and back, then each
/// seat's own questions up to the new game's first priority; every answer is the engine's to accept, and the real game is as it was.
#[test]
fn a_search_goes_through_a_restart() {
    let prior = prior();
    for actions in ["", RESTART] {
        let (mut game, mut request) = handed(actions);
        let in_play = game.state.clone();
        let mut searched = 0;
        loop {
            let k = Knowledge::of(&game, request.player);
            let config = Config { worlds: 4, seed: 7, reuse_check: true, ..Config::simulations(48) };
            let d = search::search(&game, &request, &k, InfoMode::Hidden, table(), &Uniform, &config, &prior, &CancelGuard::default(), &WallClock)
                .expect("a search answers");
            if let Some(s) = &d.search {
                searched += 1;
                assert_eq!(s.fresh_mismatched, 0, "a world the seat could tell from its game");
            }
            if searched == 1 && !game.state.restarted() {
                assert!(game.state == in_play, "a search moves nothing of the game");
            }
            if actions.is_empty() || game.state.turn.number == 1 {
                game.answer(request.id, request.player, d.answer).expect("the answer is taken");
                break;
            }
            // Up to the restart the script's own line is followed: the ability resolves.
            let answer = if game.state.restarted() { d.answer } else { Answer::Pass };
            game.answer(request.id, request.player, answer).expect("the answer is taken");
            request = game.pending().cloned().expect("a question");
        }
        assert!(searched > 0);
        assert_eq!(game.state.restarted(), !actions.is_empty());
    }
}
