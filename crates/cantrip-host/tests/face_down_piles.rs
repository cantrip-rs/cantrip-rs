//! What each seat is told of cards exiled face down in piles (CR 406.3, 406.3a, 700.3): only a player told to look at a pile is
//! told what is in it - by its view, its events or a question put to it - and a pile turned face up is seen by every seat for as
//! long as it stays in exile, not only at the step it was turned.

use std::collections::BTreeSet;
use std::path::Path;

use cantrip_host::protocol::{ActionKindView, AnswerPayload, TakeActionAnswer, ViewHandle};
use cantrip_host::session::Session;
use serde_json::Value;

/// One question of a scenario, with what each seat had been sent when it was asked.
struct Moment {
    /// The seat asked.
    seat: i64,
    prompt: String,
    step: Value,
}

impl Moment {
    /// Everything this step sent `seat`: its view, its events and the questions put to it.
    fn told(&self, seat: i64) -> String {
        let key = seat.to_string();
        let asked: Vec<&Value> = self.step["Requests"].as_array().unwrap().iter().filter(|r| r["Seat"] == seat).collect();
        format!("{}{}{}", self.step["Views"][&key], self.step["Events"][&key], serde_json::to_string(&asked).unwrap())
    }

    /// The names `seat` sees in exile, and how many cards it sees there without knowing them.
    fn exile(&self, seat: i64) -> (BTreeSet<&str>, usize) {
        let cards = || self.step["Views"][seat.to_string()]["Objects"].as_array().unwrap().iter().filter(|o| o["Zone"] == "Exile");
        let known = cards().filter(|o| o["Known"] == true).map(|o| o["CardId"].as_str().unwrap()).collect();
        (known, cards().filter(|o| o["Known"] == false).count())
    }
}

/// Every question of the scenario `name`, all of its `seats` seats driven, answered as the script says; it must pass.
fn moments(name: &str, seats: i32) -> Vec<Moment> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scenarios").join(format!("{name}.cantrip"));
    let text = std::fs::read_to_string(path).unwrap();
    let driven: Vec<i32> = (1..=seats).collect();
    let mut session = Session::scenario(&text, name, Vec::new(), &driven).map_err(|r| r.detail).unwrap();
    let mut step = session.step();
    let mut out = Vec::new();
    for _ in 0..20_000 {
        if let Some(verdict) = step["Scenario"]["Verdict"].as_object() {
            assert_eq!(verdict["Passed"], true, "{name}: {}", verdict["Report"]);
            out.push(Moment { seat: 0, prompt: String::new(), step });
            return out;
        }
        let expected = step["Scenario"]["Expected"].clone();
        let answer: AnswerPayload = if expected["Undo"] == true {
            AnswerPayload::TakeActionAnswer(TakeActionAnswer::new(ActionKindView::UndoManaAbility, ViewHandle::NONE))
        } else {
            serde_json::from_value(expected["Answer"].clone()).unwrap()
        };
        let (id, seat) = (expected["RequestId"].as_u64().unwrap() as u32, expected["Seat"].as_i64().unwrap());
        out.push(Moment { seat, prompt: step["Requests"].to_string(), step });
        step = session.answer(id, seat as i32, &answer).map_err(|r| r.detail).unwrap();
    }
    panic!("{name}: the scenario went on too long");
}

/// The first moment `seat` is asked a question that says `words`.
fn asked(moments: &[Moment], seat: i64, words: &str) -> usize {
    moments.iter().position(|m| m.seat == seat && m.prompt.contains(words)).unwrap_or_else(|| {
        let put: Vec<&str> = moments.iter().filter(|m| m.seat == seat && !m.prompt.contains("PriorityPromptMessage")).map(|m| m.prompt.as_str()).collect();
        panic!("seat {seat} was never asked {words:?}, but: {}", put.join("\n"))
    })
}

#[test]
fn hostile_negotiations_shows_a_pile_to_all_once_it_is_turned_up_and_the_other_to_its_controller_alone() {
    let all = moments("hostile-negotiations-in-a-three-player-game-with-four-cards-gives-the-face-down-pile-unseen", 3);
    let every = BTreeSet::from(["Counterspell", "Lightning Bolt", "Memnite", "Shock"]);
    let turned_up = BTreeSet::from(["Counterspell", "Lightning Bolt", "Shock"]);
    // Its controller chooses the pile to turn up, having looked at both.
    let looking = asked(&all, 1, "Memnite");
    assert_eq!(all[looking].exile(1), (every.clone(), 0));
    for moment in &all[..=looking] {
        for name in &every {
            assert!(!moment.told(2).contains(name) && !moment.told(3).contains(name), "{name} is told before its pile is turned up");
        }
    }
    // The pile stays up while a later question is put to one opponent; the other pile is a number of cards.
    let choosing = asked(&all, 3, "Face-down pile");
    assert!(choosing > looking + 1, "a question between the turning and this one: which opponent chooses");
    assert!(all[choosing].prompt.contains("Face-down pile: 1 card"), "{}", all[choosing].prompt);
    assert_eq!(all[choosing].exile(1), (every, 0));
    for seat in [2, 3] {
        assert_eq!(all[choosing].exile(seat), (turned_up.clone(), 1), "seat {seat}");
    }
    // It goes to the hand unseen.
    for moment in &all {
        assert!(!moment.told(2).contains("Memnite") && !moment.told(3).contains("Memnite"), "an opponent is told of the face-down card");
    }
}

#[test]
fn abstract_performance_shows_its_face_down_pile_to_nobody_and_then_to_the_player_who_keeps_it() {
    let all = moments("abstract-performance-casts-one-spell-of-the-kept-face-down-pile-free", 2);
    let face_up = BTreeSet::from(["Counterspell", "Dark Ritual", "Memnite", "Ornithopter"]);
    let choosing = asked(&all, 2, "Face-down pile");
    assert!(all[choosing].prompt.contains("Face-down pile: 4 cards"), "{}", all[choosing].prompt);
    for seat in [1, 2] {
        assert_eq!(all[choosing].exile(seat), (face_up.clone(), 4), "seat {seat}");
    }
    for moment in &all[..=choosing] {
        for name in ["Hill Giant", "Shock", "Lightning Bolt"] {
            assert!(!moment.told(1).contains(name) && !moment.told(2).contains(name), "{name} is told before anyone may look");
        }
    }
    // The controller looks at the pile it keeps; the opponent learns only of the spell cast.
    let casting = asked(&all, 1, "CastFree");
    assert_eq!(all[casting].exile(1), (BTreeSet::from(["Hill Giant", "Island", "Lightning Bolt", "Shock"]), 0));
    assert_eq!(all[casting].exile(2), (BTreeSet::new(), 4));
    for moment in &all {
        assert!(!moment.told(2).contains("Shock") && !moment.told(2).contains("Lightning Bolt"), "the opponent is told of a card kept unseen");
    }
    assert!(all.iter().any(|m| m.told(2).contains("Hill Giant")), "a spell cast is seen");
}

#[test]
fn abstract_performance_with_only_a_face_down_pile_tells_no_seat_what_is_in_it() {
    let all = moments("abstract-performance-in-a-three-player-game-with-three-cards-can-leave-an-empty-pile", 3);
    let choosing = asked(&all, 3, "Face-down pile");
    for moment in &all[..=choosing] {
        for seat in 1..=3 {
            assert!(!moment.told(seat).contains("Hill Giant") && !moment.told(seat).contains("Shock"), "seat {seat} is told of the pile");
        }
    }
    for seat in 1..=3 {
        assert_eq!(all[choosing].exile(seat), (BTreeSet::new(), 3), "seat {seat}");
    }
    assert!(all.iter().any(|m| m.told(2).contains("Hill Giant")), "it is seen in the graveyard");
}
