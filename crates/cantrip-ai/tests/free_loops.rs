//! A free activation that leads back to where it began - Lightning Greaves ("Equip {0}") moved from one creature to
//! another and back - is not chosen forever: the network answers each position on its own, and a seat that liked the
//! equip once would like it every time the position came round, and never end its turn.

use std::time::Duration;

use cantrip_ai::Knowledge;
use cantrip_ai::cancel::board_hash;
use cantrip_ai::net::{Decision, Payment};
use cantrip_engine::*;
use cantrip_obs::InfoMode;
use cantrip_obs::factor::FactoredAnswer;
use cantrip_script::GameScript;

/// Bot1 has Lightning Greaves and two creatures, and plays on from its main phase.
const SCRIPT: &str = "\
[Bot1 Deck]
Forest
Black Lotus
Mox Emerald
Lightning Greaves
Llanowar Elves
Arbor Elf
Forest x12

[Bot2 Deck]
Island x16

[Actions]
Bot1.Hand.Forest.Play
Bot1.Hand.Mox Emerald.Cast
Bot1.Hand.Black Lotus.Cast
Bot1.Battlefield.Forest.Activate
Bot1.Hand.Llanowar Elves.Cast
Bot1.Battlefield.Mox Emerald.Activate
Bot1.Hand.Arbor Elf.Cast
Bot1.Battlefield.Black Lotus.Activate(Color: Green)
Bot1.Hand.Lightning Greaves.Cast
[Handover Bot1.Pass]

[Expect]
Turn = 1
";

fn on_the_battlefield(game: &Game, name: &str) -> ObjectId {
    let found = game.state.zones.iter().flatten().copied().find(|&id| game.state.obj(id).zone == Zone::BATTLEFIELD && game.name(id) == name);
    found.unwrap_or_else(|| panic!("no {name} on the battlefield"))
}

/// The free equip of `greaves`, if it is offered.
fn equip(request: &Request, greaves: ObjectId) -> Option<Action> {
    let RequestKind::Priority { options } = &request.kind else {
        return None;
    };
    options.iter().find(|o| o.kind == ActionKind::ActivateAbility && o.source == Some(greaves)).map(Action::of)
}

/// Plays Bot1's main phase as a seat that equips the Greaves to the creature that does not have them for as long as it
/// may, and else passes. `each` is done to the game after every equip. Returns how many equips it made, `limit` at most.
fn equips(limit: usize, each: impl Fn(&mut Game)) -> usize {
    let script = GameScript::parse(SCRIPT, "greaves-loop").expect("the script parses");
    let result = cantrip_script::run(&script).unwrap_or_else(|f| panic!("{}\n{}", f.message, f.report));
    assert!(result.handed_over, "handed over in the main phase");
    let mut game = result.game;
    // The script stops with the Greaves still on the stack.
    while !game.state.stack.is_empty() {
        let request = game.pending().cloned().expect("a request");
        game.answer(request.id, request.player, Answer::Pass).expect("a pass is taken");
    }
    let greaves = on_the_battlefield(&game, "Lightning Greaves");
    let elves = [on_the_battlefield(&game, "Llanowar Elves"), on_the_battlefield(&game, "Arbor Elf")];
    let mut payments = vec![Payment::default(); 2];
    let mut made = 0;
    while made < limit && game.state.turn.number == 1 {
        let request = game.pending().cloned().expect("a request");
        let p = request.player.index();
        let knowledge = Knowledge::of(&game, request.player);
        let settled = game.state.stack.is_empty();
        let decided = payments[p]
            .decide(&game, &request, &knowledge, InfoMode::Decklist, |asked, guard| {
                // What the search is handed filters as the seat's own requests are.
                let searched = guard.clone().filtered(&game, &request);
                assert_eq!(equip(&searched, greaves).is_some(), equip(asked, greaves).is_some());
                let answer = match equip(asked, greaves) {
                    Some(mut action) if settled => {
                        action.targets = vec![Target::Object(elves[made % 2])];
                        Answer::Act(action)
                    }
                    _ if matches!(asked.kind, RequestKind::DeclareAttackers { .. }) => Answer::Attack(Vec::new()),
                    _ => Answer::Pass,
                };
                Ok(Decision {
                    answer,
                    factored: FactoredAnswer::Pass,
                    value: 0.0,
                    evaluations: 0,
                    rejected: Vec::new(),
                    fallback: false,
                    late: false,
                    steps: 0,
                    encode: Duration::ZERO,
                    evaluate: Duration::ZERO,
                    search: None,
                })
            })
            .expect("an answer");
        let equipped = matches!(decided.answer, Answer::Act(_));
        payments[p].played(&game, board_hash(&game.state), &request, &decided.answer);
        game.answer(request.id, request.player, decided.answer).expect("the answer is taken");
        if equipped {
            made += 1;
            each(&mut game);
        }
    }
    made
}

#[test]
fn a_free_equip_moved_back_and_forth_is_given_up() {
    // Onto the first creature from nowhere, then to the second, back, and to the second from the first again: the same
    // equip in the same position.
    assert_eq!(equips(100, |_| {}), 4);
}

#[test]
fn a_free_equip_that_gains_something_each_time_goes_on() {
    assert_eq!(equips(30, |game| game.state.players[0].life += 1), 30);
}
