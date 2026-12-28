//! A card cast as an effect resolves "by paying an amount of {E}" (CR 107.14, 118.9, `CastTerms::energy`): the AI player is offered
//! the cast, its answers are the engine's to accept whether it takes the cast or not, and its turn goes on to its end.

use cantrip_ai::eval::{Evaluator, FeatureBatch, Outputs};
use cantrip_ai::net::{self, Choice};
use cantrip_ai::record::table;
use cantrip_ai::{EvalError, Knowledge};
use cantrip_engine::*;
use cantrip_obs::InfoMode;
use cantrip_script::GameScript;

/// The first legal option taken at every step, or (`last`) the last one.
struct Always {
    last: bool,
}

impl Evaluator for Always {
    fn evaluate(&self, b: &FeatureBatch) -> Result<Outputs, EvalError> {
        let preference = |i: usize| if self.last { i as f32 } else { -(i as f32) };
        Ok(Outputs {
            value: vec![0.0; b.rows],
            policy: b.options.iter().map(|&(_, n)| (0..n).map(preference).collect()).collect(),
            aux: vec![[0.0; 2]; b.rows],
        })
    }
}

/// Amped Raptor gives Bot1 two energy and exiles Shock, which it may cast for one; Bot1 has no mana for {R}.
const RAPTOR: &str = "\
[Bot1 Deck]
Black Lotus
Amped Raptor
Island x5
Shock
Island x10

[Bot2 Deck]
Island x18

[Actions]
Bot1.Hand.Black Lotus.Cast
Bot1.Battlefield.Black Lotus.Activate(Color: Red)
Bot1.Hand.Amped Raptor.Cast
[Handover Bot1.Accept]
";

/// The game at the question whether to cast Shock.
fn asked() -> Game {
    let script = GameScript::parse(RAPTOR, "energy-cast-offered").expect("the script parses");
    let result = cantrip_script::run(&script).unwrap_or_else(|f| panic!("{}\n{}", f.message, f.report));
    assert!(result.handed_over, "Bot1 is asked whether to cast Shock");
    result.game
}

/// What the AI player with `seat` for a network answers to the pending question.
fn answer(game: &Game, seat: &Always) -> Answer {
    let request = game.pending().expect("a request");
    let knowledge = Knowledge::of(game, request.player);
    net::answer(game, request, &knowledge, InfoMode::Full, table(), seat, Choice::Best).expect("an answer").answer
}

fn give(game: &mut Game, answer: Answer) {
    let request = game.pending().cloned().expect("a request");
    game.answer(request.id, request.player, answer).expect("the answer is taken");
    game.run();
}

#[test]
fn an_ai_seat_offered_a_cast_for_energy_can_take_it_or_leave_it() {
    let game = asked();
    let answers = [false, true].map(|last| answer(&game, &Always { last }));
    assert!(answers.contains(&Answer::Yes) && answers.contains(&Answer::No), "{answers:?}");
}

/// After the question the seats answer as the AI player does, each time with the last option it is given (at a target the first is to
/// cancel the cast): Shock gets a target and costs one of the two counters.
#[test]
fn an_ai_seat_pays_for_the_cast_and_plays_on() {
    for (cast, energy) in [(Answer::Yes, 1), (Answer::No, 2)] {
        let mut game = asked();
        give(&mut game, cast);
        let mut answers = 0;
        while game.state.turn.number == 1 {
            answers += 1;
            assert!(answers < 200, "Bot1's turn never ended: {:?}", game.pending());
            let next = answer(&game, &Always { last: true });
            give(&mut game, next);
        }
        assert_eq!(game.state.player(PlayerId(0)).energy(), energy);
    }
}
