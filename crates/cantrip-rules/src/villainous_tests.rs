//! A villainous choice (CR 701.55) with three players: "if an opponent would face a villainous choice, they face that choice an
//! additional time" (`PlayRule::OpponentsAdditionalVillainousChoices`). Test-only cards: a permanent with an ability that has each
//! player face one, and one that says that.

use crate::{Game, Setup};
use cantrip_api::*;
use cantrip_mechanics::villainous;
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);
const LEFT: PlayerId = PlayerId(1);
const RIGHT: PlayerId = PlayerId(2);

fn villain(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    villainous::each_faces_a_choice(g, item, &[YOU, LEFT, RIGHT], [Label::Card(item.ability.card, 0), Label::Card(item.ability.card, 1)], |g, _, chosen| {
        g.add_counters(item.object, if chosen == 0 { CounterKind::PlusOne } else { CounterKind::Charge }, 1);
        Ok(())
    })
}

static VILLAIN: CardDef = CardDef {
    name: "Villainous Test Villain",
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[ability(Cost::NONE, villain, "Each player faces a villainous choice.")],
    labels: &["this", "that"],
    ..CardDef::BLANK
};
static AGAIN: CardDef = CardDef {
    name: "Villainous Test Prosecutor",
    types: TypeSet::of(&[CardType::Artifact]),
    play_rules: &[PlayRule::OpponentsAdditionalVillainousChoices(1)],
    ..CardDef::BLANK
};
static FILLER: CardDef = CardDef { name: "Villainous Test Filler", types: TypeSet::of(&[CardType::Land]), has_cost: false, ..CardDef::BLANK };

fn put(g: &mut Game, def: &'static CardDef, player: PlayerId) -> ObjectId {
    let mut obj = Obj::new(g.cards.id_of(def), player, Zone::BATTLEFIELD);
    obj.timestamp = g.state.timestamp();
    let id = g.state.push_obj(obj);
    g.state.zone_push(Zone::BATTLEFIELD, id);
    g.state.see_statics();
    id
}

/// Who is asked, in order, as each chooses the first option the first time and the second from then on; and the counters left.
fn faced(again: &[PlayerId]) -> (Vec<PlayerId>, (i32, i32)) {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&VILLAIN, &AGAIN, &FILLER])));
    let deck = || vec![table.id_of(&FILLER); 20];
    let mut g = Game::new(table, &Setup { decks: vec![deck(), deck(), deck()], ..Default::default() });
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    g.state.update_turn(|t| {
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    g.state.frame_push(Frame::new(FrameKind::Priority));
    let villain = put(&mut g, &VILLAIN, YOU);
    for &player in again {
        put(&mut g, &AGAIN, player);
    }
    g.run();
    let r = g.pending().cloned().expect("a question");
    let RequestKind::Priority { options } = &r.kind else { panic!("unexpected {:?}", r.kind) };
    let option = options.iter().find(|o| o.kind == ActionKind::ActivateAbility && o.source == Some(villain)).expect("the ability is offered");
    g.answer(r.id, r.player, Answer::Act(Action::of(option))).unwrap();
    let mut asked = Vec::new();
    for _ in 0..40 {
        g.run();
        let r = g.pending().cloned().expect("a question");
        let answer = match &r.kind {
            RequestKind::Priority { .. } if g.state.stack.is_empty() => break,
            RequestKind::Priority { .. } => Answer::Pass,
            RequestKind::ChooseModes { .. } => {
                let before = asked.contains(&r.player);
                asked.push(r.player);
                Answer::Modes(vec![u8::from(before)])
            }
            other => panic!("unexpected {other:?}"),
        };
        g.answer(r.id, r.player, answer).unwrap();
    }
    let o = g.state.obj(villain);
    (asked, (o.counters(CounterKind::PlusOne), o.counters(CounterKind::Charge)))
}

/// Each opponent of the permanent's controller chooses again, freely, before the next player does; its controller does not. Several
/// add up (CR 616.1).
#[test]
fn an_opponent_faces_the_choice_an_additional_time_for_each_permanent_that_says_so() {
    assert_eq!(faced(&[]), (vec![YOU, LEFT, RIGHT], (3, 0)));
    assert_eq!(faced(&[YOU]), (vec![YOU, LEFT, LEFT, RIGHT, RIGHT], (3, 2)));
    assert_eq!(faced(&[YOU, YOU]), (vec![YOU, LEFT, LEFT, LEFT, RIGHT, RIGHT, RIGHT], (3, 4)));
    assert_eq!(faced(&[LEFT]), (vec![YOU, YOU, LEFT, RIGHT, RIGHT], (3, 2)));
}
