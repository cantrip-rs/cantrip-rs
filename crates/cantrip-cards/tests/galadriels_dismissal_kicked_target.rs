//! Galadriel's Dismissal kicked: "each creature target player controls phases out instead" (CR 702.33g). It has one target, a
//! player, which must be chosen (CR 601.2c). A scenario can't say that choosing none is refused, so it is shown here.
use cantrip_api::*;
use cantrip_engine::{Action, Answer, Game as RulesGame, RequestKind, Setup, card, cards};
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);

#[test]
fn a_kicked_dismissal_must_have_one_player_for_its_target() {
    let island = card("Island").unwrap();
    let mut game = RulesGame::new(cards(), &Setup { decks: vec![vec![island; 20], vec![island; 20]], ..Default::default() });
    while !game.state.agenda.is_empty() {
        game.state.frame_remove(0);
    }
    game.state.update_turn(|t| {
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    game.state.frame_push(Frame::new(FrameKind::Priority));
    // A creature on the battlefield, which only the spell cast without its kicker could target.
    let creature = game.state.push_obj(Obj::new(card("Memnite").unwrap(), YOU, Zone::BATTLEFIELD));
    game.state.zone_push(Zone::BATTLEFIELD, creature);
    let dismissal = game.state.push_obj(Obj::new(card("Galadriel's Dismissal").unwrap(), YOU, Zone::hand(YOU)));
    game.state.zone_push(Zone::hand(YOU), dismissal);
    game.state.add_mana(YOU, Mana::W, 4, ObjectId::NONE, None, ManaLasts::Step, false);

    game.run();
    let request = game.pending().cloned().unwrap();
    let RequestKind::Priority { options } = &request.kind else { panic!("priority: {:?}", request.kind) };
    let cast = options.iter().find(|o| o.source == Some(dismissal)).expect("the Dismissal can be cast");
    game.answer(request.id, YOU, Answer::Act(Action::of(cast))).unwrap();
    game.run();
    let request = game.pending().cloned().unwrap();
    assert!(matches!(request.kind, RequestKind::PayCosts { announcing: true, .. }), "{:?}", request.kind);
    game.answer(request.id, YOU, Answer::Announce(1)).unwrap();
    game.run();

    let request = game.pending().cloned().unwrap();
    let RequestKind::ChooseTarget { candidates, least, count, .. } = &request.kind else { panic!("a target: {:?}", request.kind) };
    assert_eq!((*least, *count), (1, 1));
    assert_eq!(*candidates, [Target::Player(YOU), Target::Player(PlayerId(1))]);
    assert!(game.answer(request.id, YOU, Answer::Targets(Vec::new())).is_err(), "no target is no answer");
    game.answer(request.id, YOU, Answer::Targets(vec![Target::Player(PlayerId(1))])).unwrap();
}
